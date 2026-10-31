//! On-device word-problem understanding with the Needle 2 model (Cactus Compute, Apache-2.0).
//! The 45M model runs fully offline inside the app. It only chooses the arithmetic
//! expression; the calculator's own evaluator computes the answer, so the model can
//! never invent a wrong number.
//!
//! Model + engine: https://huggingface.co/Cactus-Compute/needle2 (see third_party/needle).

/// Tool catalogue the model may call: one tool, the expression that solves the problem.
pub const TOOLS_JSON: &str = r#"[{"name":"calculate","description":"Evaluate the arithmetic expression that answers the math word problem","parameters":{"type":"object","properties":{"expression":{"type":"string","description":"Arithmetic expression that solves the problem: numbers, + - * / ^ ( ) and sqrt(). No units, no words."}},"required":["expression"]}}]"#;

/// Below this model confidence the answer is discarded and the rule-based reader is used.
pub const MIN_CONFIDENCE: f64 = 0.5;

pub struct NeedleAnswer {
    pub expression: String,
    pub confidence: f64,
}

/// Reads the engine's JSON reply: the `calculate` call and its confidence.
pub fn extract_expression(json: &str) -> Option<NeedleAnswer> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let confidence = v.get("confidence").and_then(|c| c.as_f64()).unwrap_or(0.0);
    let calls = v.get("function_calls")?.as_array()?;
    let call = calls
        .iter()
        .find(|c| c.get("name").and_then(|n| n.as_str()) == Some("calculate"))?;
    let expression = call.pointer("/arguments/expression")?.as_str()?.to_string();
    Some(NeedleAnswer { expression, confidence })
}

/// Keeps only what our evaluator understands: digits, + - * / ^ % ( ) and sqrt().
/// Returns None when the model emitted anything else (units, words, unknown functions).
pub fn sanitize_expression(raw: &str) -> Option<String> {
    let first = raw.lines().next().unwrap_or("").trim();
    let s = first
        .replace(',', ".")
        .replace(['×', '·'], "*")
        .replace(['÷', '∶'], "/")
        .replace(['−', '–'], "-")
        .replace("**", "^");
    if s.is_empty() || s.chars().count() > 200 {
        return None;
    }
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() || "+-*/^(). %".contains(c) {
            out.push(c);
        } else if c.is_ascii_alphabetic() {
            let rest: String = std::iter::once(c).chain(chars.clone().take(4)).collect();
            if rest.starts_with("sqrt") {
                out.push_str("sqrt");
                for _ in 0..3 {
                    chars.next();
                }
            } else {
                return None;
            }
        } else {
            return None;
        }
    }
    let out = out.trim().to_string();
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

/// Best-effort unit mentioned in a word problem (display only, never part of the math).
pub fn detect_unit(text: &str) -> Option<&'static str> {
    let low = text.to_lowercase();
    const UNITS: &[(&[&str], &str)] = &[
        (&["€", "eur", "euro", "litas", "litų"], "EUR"),
        (&["$", "usd", "dollar", "doleri", "dolerių", "doleris"], "USD"),
        (&["km/h", "kmh", "km/val", "kilometrų per valandą"], "km/h"),
        (&["kilometr", " km", "kilometer"], "km"),
        (&["kilogram", " kg", "kilogramų"], "kg"),
        (&["centimetr", " cm"], "cm"),
        (&["metr", " m ", "meter"], "m"),
        (&["litr", "liter", " l "], "L"),
        (&["minuči", " min", "minute"], "min"),
        (&["valand", " hour", "val."], "h"),
    ];
    UNITS
        .iter()
        .find(|(keys, _)| keys.iter().any(|k| low.contains(k)))
        .map(|(_, u)| *u)
}

/// "date: 2026-10-31 20:55; locale: lt; device: phone" - environment facts for the model.
pub fn system_facts(now_unix: f64, lang_code: &str) -> String {
    // civil date from days (Howard Hinnant's algorithm)
    let days = (now_unix as i64).div_euclid(86_400);
    let secs = (now_unix as i64).rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "date: {y:04}-{m:02}-{d:02} {:02}:{:02}; locale: {lang_code}; device: phone",
        secs / 3600,
        (secs % 3600) / 60
    )
}

/// Solves a word problem fully offline. Returns (expression, confidence).
/// `fresh_session` starts a new conversation; false continues the previous one (follow-ups).
/// Always None on non-Android builds, when the engine failed to load, or when the reply
/// is below MIN_CONFIDENCE or fails to evaluate - callers fall back to the rule-based reader.
pub fn solve(text: &str, fresh_session: bool) -> Option<(String, f64)> {
    #[cfg(target_os = "android")]
    {
        let raw = imp::complete(text, fresh_session)?;
        let ans = extract_expression(&raw)?;
        if ans.confidence < MIN_CONFIDENCE {
            return None;
        }
        let expr = sanitize_expression(&ans.expression)?;
        crate::expr::eval_text(&expr)?;
        return Some((expr, ans.confidence));
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (text, fresh_session);
        None
    }
}

/// Human status of the on-device model for the Ask screen.
pub fn status() -> &'static str {
    #[cfg(target_os = "android")]
    {
        if imp::available() {
            return "ready";
        }
        return "unavailable";
    }
    #[cfg(not(target_os = "android"))]
    {
        "unavailable"
    }
}

/// Drops the conversation (next query starts fresh).
pub fn reset() {
    #[cfg(target_os = "android")]
    imp::reset_engine();
}

#[cfg(target_os = "android")]
mod imp {
    use std::ffi::{c_char, c_int, CString};
    use std::sync::{Mutex, OnceLock};

    extern "C" {
        fn needle_load(cact: *const u8, n: u64) -> c_int;
        fn needle_init(
            system_prompt: *const c_char,
            tools_json: *const c_char,
            tool_index_path: *const c_char,
        ) -> c_int;
        fn needle_complete(
            input: *const c_char,
            max_new_tokens: c_int,
            out: *mut c_char,
            out_capacity: c_int,
        ) -> c_int;
        fn needle_reset();
    }

    /// The 13.7MB model, baked into the native library. Never leaves the phone.
    static MODEL: &[u8] = include_bytes!("../third_party/needle/needle2.cact");

    struct State {
        ready: bool,
    }

    static ENGINE: OnceLock<Mutex<State>> = OnceLock::new();

    fn engine() -> &'static Mutex<State> {
        ENGINE.get_or_init(|| {
            let ok = unsafe { needle_load(MODEL.as_ptr(), MODEL.len() as u64) } >= 0;
            let facts = CString::new(crate::needle::system_facts(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs_f64())
                    .unwrap_or(0.0),
                crate::i18n::LANGS[crate::i18n::lang()],
            ))
            .unwrap_or_default();
            let tools = CString::new(crate::needle::TOOLS_JSON).unwrap_or_default();
            let ok = ok
                && unsafe { needle_init(facts.as_ptr(), tools.as_ptr(), std::ptr::null()) } >= 0;
            if !ok {
                log::warn!("needle: engine failed to initialize");
            }
            Mutex::new(State { ready: ok })
        })
    }

    pub fn available() -> bool {
        engine().lock().map(|s| s.ready).unwrap_or(false)
    }

    pub fn complete(input: &str, fresh: bool) -> Option<String> {
        let guard = engine().lock().ok()?;
        if !guard.ready {
            return None;
        }
        if fresh {
            unsafe { needle_reset() }
        }
        let cin = CString::new(input).ok()?;
        let mut buf = vec![0u8; 4096];
        let n = unsafe {
            needle_complete(cin.as_ptr(), 200, buf.as_mut_ptr() as *mut c_char, buf.len() as c_int)
        };
        drop(guard);
        if n < 0 {
            return None;
        }
        buf.truncate(buf.iter().position(|&b| b == 0).unwrap_or(buf.len()));
        String::from_utf8(buf).ok()
    }

    pub fn reset_engine() {
        if let Some(m) = ENGINE.get() {
            if let Ok(g) = m.lock() {
                if g.ready {
                    unsafe { needle_reset() }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_the_calculate_call() {
        let j = r#"{"type":"call","function_calls":[{"name":"calculate","arguments":{"expression":"80 * (1 - 25 / 100)"}}],"reasoning":"'25% discount' -> 25/100","confidence":0.93}"#;
        let a = extract_expression(j).unwrap();
        assert_eq!(a.expression, "80 * (1 - 25 / 100)");
        assert!((a.confidence - 0.93).abs() < 1e-9);
    }

    #[test]
    fn rejects_off_topic_replies() {
        assert!(extract_expression(r#"{"type":"call","function_calls":[],"confidence":0.1}"#).is_none());
        assert!(extract_expression("not json").is_none());
    }

    #[test]
    fn sanitizes_model_output() {
        assert_eq!(sanitize_expression("80 * (1 - 25 / 100)"), Some("80 * (1 - 25 / 100)".into()));
        assert_eq!(sanitize_expression("60 × 3 ÷ 2"), Some("60 * 3 / 2".into()));
        assert_eq!(sanitize_expression("sqrt(144)"), Some("sqrt(144)".into()));
        assert_eq!(sanitize_expression("3 apples + 4"), None);
        assert_eq!(sanitize_expression("2^10\nThe answer is 1024"), Some("2^10".into()));
        assert_eq!(sanitize_expression(""), None);
        assert_eq!(sanitize_expression("sin(30)"), None);
    }

    #[test]
    fn sanitized_expressions_evaluate() {
        for (raw, want) in [
            ("80 * (1 - 25 / 100)", 60.0),
            ("60 * 3", 180.0),
            ("(4 + 8 + 12) / 3", 8.0),
        ] {
            let e = sanitize_expression(raw).unwrap();
            let v = crate::expr::eval_text(&e).unwrap();
            assert!((v - want).abs() < 1e-9, "{e}");
        }
    }

    #[test]
    fn detects_units() {
        assert_eq!(detect_unit("A jacket costs 80 euros"), Some("EUR"));
        assert_eq!(detect_unit("Automobilis važiuoja 60 km/h"), Some("km/h"));
        assert_eq!(detect_unit("kelią 120 km nuvažiavo"), Some("km"));
        assert_eq!(detect_unit("2 kg of apples"), Some("kg"));
        assert_eq!(detect_unit("how much is 3 times 4"), None);
    }

    #[test]
    fn system_facts_look_right() {
        let f = system_facts(1_761_000_000.0, "lt");
        assert!(f.starts_with("date: 2025-10-"), "{f}");
        assert!(f.contains("locale: lt"), "{f}");
        assert!(f.contains("device: phone"), "{f}");
    }

    #[test]
    fn host_stub_is_none() {
        assert!(solve("2 plus 2", true).is_none());
    }
}
