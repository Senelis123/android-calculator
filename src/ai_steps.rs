//! Step-by-step evaluation of a plain arithmetic expression, shown under AI solutions.
//! Independent tiny evaluator: numbers, + - * / ^ %, parentheses and sqrt().
//! Records each reduction as one human-readable line.

use crate::expr::display_num;

/// Raw dot-decimal for substitution back into the expression (display_num uses commas).
fn raw(v: f64) -> String {
    format!("{v}")
}

fn fmt_op(a: f64, op: char, b: f64, r: f64) -> String {
    let pretty = match op {
        '*' => '×',
        '/' => '÷',
        '-' => '−',
        c => c,
    };
    format!("{} {} {} = {}", display_num(a), pretty, display_num(b), display_num(r))
}

#[derive(Clone, Debug, PartialEq)]
enum T {
    N(f64),
    Op(char),
}

fn lex(s: &str) -> Option<Vec<T>> {
    let mut out = vec![];
    let mut chars = s.chars().peekable();
    let mut prev_num = false;
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c.is_ascii_digit() || c == '.' {
            let mut n = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_ascii_digit() || c == '.' {
                    n.push(c);
                    chars.next();
                } else {
                    break;
                }
            }
            out.push(T::N(n.parse().ok()?));
            prev_num = true;
        } else if "+*/^%".contains(c) {
            out.push(T::Op(c));
            chars.next();
            prev_num = false;
        } else if c == '-' {
            chars.next();
            if prev_num {
                out.push(T::Op('-'));
            } else {
                // unary minus: fold into the number
                match chars.peek() {
                    Some(&d) if d.is_ascii_digit() || d == '.' => {
                        let mut n = String::from("-");
                        while let Some(&d) = chars.peek() {
                            if d.is_ascii_digit() || d == '.' {
                                n.push(d);
                                chars.next();
                            } else {
                                break;
                            }
                        }
                        out.push(T::N(n.parse().ok()?));
                        prev_num = true;
                    }
                    _ => return None,
                }
            }
            prev_num = matches!(out.last(), Some(T::N(_)));
        } else {
            return None;
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn apply(a: f64, op: char, b: f64) -> Option<f64> {
    let r = match op {
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' => {
            if b == 0.0 {
                return None;
            }
            a / b
        }
        '%' => {
            if b == 0.0 {
                return None;
            }
            a % b
        }
        '^' => a.powf(b),
        _ => return None,
    };
    r.is_finite().then_some(r)
}

/// Evaluates a flat (parenthesis-free) expression, recording one line per operation.
fn eval_flat(s: &str, steps: &mut Vec<String>) -> Option<f64> {
    let mut ts = lex(s)?;
    for prec in ["^", "*/%", "+-"] {
        let mut i = 0;
        while i < ts.len() {
            let is_op = matches!(ts.get(i), Some(T::Op(c)) if prec.contains(*c));
            if is_op && i >= 1 {
                if let (Some(T::N(a)), Some(T::Op(op)), Some(T::N(b))) =
                    (ts.get(i - 1), ts.get(i), ts.get(i + 1))
                {
                    let (a, op, b) = (*a, *op, *b);
                    let r = apply(a, op, b)?;
                    if steps.len() < 40 {
                        steps.push(fmt_op(a, op, b, r));
                    }
                    ts.splice(i - 1..=i + 1, [T::N(r)]);
                    continue;
                }
                return None;
            }
            i += 1;
        }
    }
    match ts.as_slice() {
        [T::N(v)] => Some(*v),
        _ => None,
    }
}

/// Reduction steps of an arithmetic expression, innermost parentheses first.
/// The last line is the final result. Empty when the expression cannot be read.
pub fn steps(expr: &str) -> Vec<String> {
    let mut steps = vec![];
    let mut cur = expr.replace(',', ".");
    for _ in 0..30 {
        while let Some(p) = cur.find("sqrt(") {
            // evaluate sqrt(...) as a unit
            let open = p + 4;
            let Some(close_rel) = cur[open..].find(')') else {
                return steps;
            };
            let close = open + close_rel;
            let inner = cur[open + 1..close].to_string();
            let Some(v) = eval_flat(&inner, &mut steps) else {
                return steps;
            };
            if v < 0.0 {
                return steps;
            }
            let r = v.sqrt();
            steps.push(format!("sqrt({}) = {}", display_num(v), display_num(r)));
            cur = format!("{}{}{}", &cur[..p], raw(r), &cur[close + 1..]);
        }
        let Some(open) = cur.rfind('(') else {
            break;
        };
        let Some(close_rel) = cur[open..].find(')') else {
            return steps;
        };
        let close = open + close_rel;
        let inner = cur[open + 1..close].to_string();
        let Some(v) = eval_flat(&inner, &mut steps) else {
            return steps;
        };
        cur = format!("{}{}{}", &cur[..open], raw(v), &cur[close + 1..]);
    }
    if let Some(v) = eval_flat(&cur.clone(), &mut steps) {
        if steps.is_empty() {
            steps.push(format!("= {}", display_num(v)));
        }
    }
    steps.dedup();
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discount_steps() {
        let s = steps("80 * (1 - 25 / 100)");
        assert_eq!(
            s,
            vec![
                "25 ÷ 100 = 0,25".to_string(),
                "1 − 0,25 = 0,75".to_string(),
                "80 × 0,75 = 60".to_string()
            ]
        );
    }

    #[test]
    fn precedence_and_sqrt() {
        assert_eq!(steps("2 + 3 * 4"), vec!["3 × 4 = 12", "2 + 12 = 14"]);
        assert_eq!(steps("sqrt(144) + 1"), vec!["sqrt(144) = 12", "12 + 1 = 13"]);
    }

    #[test]
    fn plain_number_and_garbage() {
        assert_eq!(steps("5"), vec!["= 5"]);
        assert!(steps("abc").is_empty());
        assert!(steps("1 / 0").is_empty());
    }

    #[test]
    fn matches_main_evaluator() {
        for e in ["80 * (1 - 25 / 100)", "(4 + 8 + 12) / 3", "2^10 - 24", "60 * 3"] {
            let last = steps(e).last().cloned().unwrap_or_default();
            let want = crate::expr::eval_text(e).unwrap();
            assert!(last.ends_with(&display_num(want)), "{e}: {last}");
        }
    }
}
