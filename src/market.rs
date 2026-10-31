//! Informational stock and cryptocurrency quotes.
//!
//! The screen only displays market data. It has no trading actions.
//! Crypto quotes use CoinGecko's public simple-price endpoint;
//! stock quotes use Yahoo Finance chart quote metadata.

use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum MarketKind {
    Crypto,
    Stocks,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Quote {
    /// Provider id: CoinGecko id for crypto, ticker for stocks (used for the history chart).
    pub id: String,
    pub symbol: String,
    pub name: String,
    pub price: f64,
    pub change_pct: Option<f64>,
    pub currency: String,
    pub info: Vec<(String, String)>,
    /// Logo image URL (CoinGecko image or favicon service); None draws an initials tile.
    pub logo: Option<String>,
    /// True when this quote came from the global search (Yahoo pipelines are used for it).
    pub from_search: bool,
}

pub const CRYPTOS: &[(&str, &str, &str)] = &[
    ("bitcoin", "BTC", "Bitcoin"),
    ("ethereum", "ETH", "Ethereum"),
    ("solana", "SOL", "Solana"),
    ("binancecoin", "BNB", "BNB"),
    ("ripple", "XRP", "XRP"),
    ("dogecoin", "DOGE", "Dogecoin"),
    ("cardano", "ADA", "Cardano"),
    ("tron", "TRX", "TRON"),
    ("avalanche-2", "AVAX", "Avalanche"),
    ("chainlink", "LINK", "Chainlink"),
    ("litecoin", "LTC", "Litecoin"),
    ("polkadot", "DOT", "Polkadot"),
];

pub const STOCKS: &[(&str, &str, &str)] = &[
    ("AAPL", "AAPL", "Apple"),
    ("MSFT", "MSFT", "Microsoft"),
    ("NVDA", "NVDA", "NVIDIA"),
    ("GOOGL", "GOOGL", "Alphabet"),
    ("AMZN", "AMZN", "Amazon"),
    ("TSLA", "TSLA", "Tesla"),
    ("META", "META", "Meta"),
    ("NFLX", "NFLX", "Netflix"),
    ("AMD", "AMD", "AMD"),
    ("INTC", "INTC", "Intel"),
    ("DIS", "DIS", "Disney"),
    ("KO", "KO", "Coca-Cola"),
    ("MCD", "MCD", "McDonald's"),
    ("NKE", "NKE", "Nike"),
];

/// History ranges shown as chips on the detail screen: (label, CoinGecko days, Yahoo range, Yahoo interval).
pub const RANGES: &[(&str, &str, &str, &str)] = &[
    ("1D", "1", "1d", "15m"),
    ("7D", "7", "5d", "1h"),
    ("1M", "30", "1mo", "1d"),
    ("3M", "90", "3mo", "1d"),
    ("1Y", "365", "1y", "1d"),
    ("MAX", "max", "max", "1mo"),
];

pub fn history_url(kind: MarketKind, id: &str, range: usize) -> String {
    let (_, days, yr, yi) = RANGES[range.min(RANGES.len() - 1)];
    match kind {
        MarketKind::Crypto => format!(
            "https://api.coingecko.com/api/v3/coins/{id}/market_chart?vs_currency=eur&days={days}"
        ),
        MarketKind::Stocks => format!(
            "https://query1.finance.yahoo.com/v8/finance/chart/{id}?range={yr}&interval={yi}"
        ),
    }
}

pub fn history_backup_url(kind: MarketKind, id: &str, range: usize) -> String {
    let (_, _, yr, yi) = RANGES[range.min(RANGES.len() - 1)];
    match kind {
        MarketKind::Crypto => history_url(kind, id, range),
        MarketKind::Stocks => {
            format!(
                "https://query2.finance.yahoo.com/v8/finance/chart/{id}?range={yr}&interval={yi}"
            )
        }
    }
}

/// Price points (unix seconds, price), oldest first. Empty when the reply is not understood.
pub fn parse_history(kind: MarketKind, json: &str) -> Vec<(f64, f64)> {
    let Ok(root): Result<Value, _> = serde_json::from_str(json) else {
        return vec![];
    };
    let mut out = vec![];
    match kind {
        MarketKind::Crypto => {
            if let Some(a) = root.get("prices").and_then(Value::as_array) {
                for p in a {
                    let (t, v) = (
                        p.get(0).and_then(Value::as_f64),
                        p.get(1).and_then(Value::as_f64),
                    );
                    if let (Some(t), Some(v)) = (t, v) {
                        if v.is_finite() {
                            out.push((t / 1000.0, v));
                        }
                    }
                }
            }
        }
        MarketKind::Stocks => {
            let r = root.pointer("/chart/result/0");
            let ts = r.and_then(|r| r.get("timestamp")).and_then(Value::as_array);
            let cl = r
                .and_then(|r| r.pointer("/indicators/quote/0/close"))
                .and_then(Value::as_array);
            if let (Some(ts), Some(cl)) = (ts, cl) {
                for (t, c) in ts.iter().zip(cl.iter()) {
                    if let (Some(t), Some(c)) = (t.as_f64(), c.as_f64()) {
                        if c.is_finite() {
                            out.push((t, c));
                        }
                    }
                }
            }
        }
    }
    out
}

pub fn crypto_url() -> String {
    crypto_markets_url(&CRYPTOS.iter().map(|(id, _, _)| *id).collect::<Vec<_>>())
}

/// CoinGecko /coins/markets for a set of ids: price, 24h change, cap, volume and logo in one call.
pub fn crypto_markets_url(ids: &[&str]) -> String {
    format!(
        "https://api.coingecko.com/api/v3/coins/markets?vs_currency=eur&ids={}&price_change_percentage=24h",
        ids.join(",")
    )
}

/// Live worldwide counts (active coins, exchanges).
pub fn global_url() -> String {
    "https://api.coingecko.com/api/v3/global".into()
}

/// Minimal percent-encoding for a search query.
pub fn urlencode(q: &str) -> String {
    let mut out = String::new();
    for b in q.trim().bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Yahoo Finance search: any listed asset in the world (stocks, ETFs, crypto, indices, FX).
pub fn search_url(q: &str) -> String {
    format!(
        "https://query1.finance.yahoo.com/v1/finance/search?q={}&quotesCount=12&newsCount=0&listsCount=0",
        urlencode(q)
    )
}

pub fn search_backup_url(q: &str) -> String {
    format!(
        "https://query2.finance.yahoo.com/v1/finance/search?q={}&quotesCount=12&newsCount=0&listsCount=0",
        urlencode(q)
    )
}

#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult {
    pub symbol: String,
    pub name: String,
    /// EQUITY, ETF, CRYPTOCURRENCY, INDEX, CURRENCY, MUTUALFUND, ...
    pub kind: String,
    pub exchange: String,
}

pub fn parse_search(json: &str) -> Vec<SearchResult> {
    let Ok(root): Result<Value, _> = serde_json::from_str(json) else {
        return vec![];
    };
    let mut out = vec![];
    if let Some(qs) = root.get("quotes").and_then(Value::as_array) {
        for q in qs {
            let kind = q.get("quoteType").and_then(Value::as_str).unwrap_or("");
            if !matches!(
                kind,
                "EQUITY" | "ETF" | "CRYPTOCURRENCY" | "INDEX" | "CURRENCY" | "MUTUALFUND"
            ) {
                continue;
            }
            let Some(symbol) = q.get("symbol").and_then(Value::as_str) else {
                continue;
            };
            let name = q
                .get("longname")
                .or_else(|| q.get("shortname"))
                .and_then(Value::as_str)
                .unwrap_or(symbol);
            out.push(SearchResult {
                symbol: symbol.into(),
                name: name.into(),
                kind: kind.into(),
                exchange: q
                    .get("exchange")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .into(),
            });
        }
    }
    out
}

/// CoinGecko search: find a coin's id and logo by name/symbol (for searched crypto).
pub fn cg_search_url(q: &str) -> String {
    format!(
        "https://api.coingecko.com/api/v3/search?query={}",
        urlencode(q)
    )
}

/// (coingecko id, symbol, name, logo url) from /search.
pub fn parse_cg_search(json: &str) -> Vec<(String, String, String, Option<String>)> {
    let Ok(root): Result<Value, _> = serde_json::from_str(json) else {
        return vec![];
    };
    root.get("coins")
        .and_then(Value::as_array)
        .map(|coins| {
            coins
                .iter()
                .take(5)
                .filter_map(|c| {
                    Some((
                        c.get("id")?.as_str()?.to_string(),
                        c.get("symbol")?.as_str()?.to_uppercase(),
                        c.get("name")?.as_str()?.to_string(),
                        c.get("large")
                            .or_else(|| c.get("thumb"))
                            .and_then(Value::as_str)
                            .map(str::to_string),
                    ))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Domains of the built-in stock list, for logo lookup via the favicon service.
fn stock_domain(symbol: &str) -> Option<&'static str> {
    Some(match symbol {
        "AAPL" => "apple.com",
        "MSFT" => "microsoft.com",
        "NVDA" => "nvidia.com",
        "GOOGL" => "abc.xyz",
        "AMZN" => "amazon.com",
        "TSLA" => "tesla.com",
        "META" => "meta.com",
        "NFLX" => "netflix.com",
        "AMD" => "amd.com",
        "INTC" => "intel.com",
        "DIS" => "thewaltdisneycompany.com",
        "KO" => "coca-colacompany.com",
        "MCD" => "mcdonalds.com",
        "NKE" => "nike.com",
        _ => return None,
    })
}

/// Logo URL for a stock: the free Google favicon service on the company's domain.
pub fn stock_logo_url(symbol: &str) -> Option<String> {
    stock_domain(symbol).map(|d| format!("https://www.google.com/s2/favicons?domain={d}&sz=128"))
}

pub fn stock_url(symbol: &str) -> String {
    format!("https://query1.finance.yahoo.com/v8/finance/chart/{symbol}?range=1d&interval=1d")
}

pub fn stock_backup_url(symbol: &str) -> String {
    format!("https://query2.finance.yahoo.com/v8/finance/chart/{symbol}?range=1d&interval=1d")
}

pub fn parse_crypto(json: &str) -> Vec<Quote> {
    let Ok(root): Result<Value, _> = serde_json::from_str(json) else {
        return vec![];
    };
    let Some(arr) = root.as_array() else {
        return vec![];
    };
    let mut out = Vec::with_capacity(arr.len());
    for c in arr {
        let Some(id) = c.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Some(price) = c
            .get("current_price")
            .and_then(Value::as_f64)
            .filter(|v| v.is_finite() && *v >= 0.0)
        else {
            continue;
        };
        let symbol = c
            .get("symbol")
            .and_then(Value::as_str)
            .unwrap_or(id)
            .to_uppercase();
        let name = c
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or(id)
            .to_string();
        let change = c
            .get("price_change_percentage_24h")
            .and_then(Value::as_f64)
            .filter(|v| v.is_finite());
        let logo = c.get("image").and_then(Value::as_str).map(str::to_string);
        let mut info = vec![];
        for (label, key) in [("Market cap", "market_cap"), ("24h volume", "total_volume")] {
            if let Some(v) = c.get(key).and_then(Value::as_f64).filter(|v| v.is_finite()) {
                info.push((label.into(), crate::expr::display_num(v)));
            }
        }
        if let Some(v) = c.get("last_updated").and_then(Value::as_str) {
            info.push((
                "Updated (UTC)".into(),
                v.replace('T', " ").trim_end_matches('Z').into(),
            ));
        }
        out.push(Quote {
            id: id.into(),
            symbol,
            name,
            price,
            change_pct: change,
            currency: "EUR".into(),
            info,
            logo,
            from_search: false,
        });
    }
    out
}

#[derive(Debug, Deserialize)]
struct YahooChart {
    chart: YahooChartInner,
}
#[derive(Debug, Deserialize)]
struct YahooChartInner {
    result: Option<Vec<YahooResult>>,
}
#[derive(Debug, Deserialize)]
struct YahooResult {
    meta: YahooMeta,
}
#[derive(Debug, Deserialize)]
struct YahooMeta {
    #[serde(rename = "regularMarketPrice")]
    regular_market_price: Option<f64>,
    #[serde(rename = "chartPreviousClose")]
    chart_previous_close: Option<f64>,
    currency: Option<String>,
    symbol: Option<String>,
    #[serde(rename = "shortName")]
    short_name: Option<String>,
}

pub fn parse_stock(json: &str, fallback_symbol: &str) -> Option<Quote> {
    let raw: Value = serde_json::from_str(json).ok()?;
    let root: YahooChart = serde_json::from_str(json).ok()?;
    let meta = root.chart.result?.into_iter().next()?.meta;
    let price = meta
        .regular_market_price
        .filter(|v| v.is_finite() && *v >= 0.0)?;
    let change_pct = meta
        .chart_previous_close
        .and_then(|prev| (prev.is_finite() && prev > 0.0).then_some((price / prev - 1.0) * 100.0));
    let symbol = meta.symbol.unwrap_or_else(|| fallback_symbol.to_string());
    let name = meta.short_name.unwrap_or_else(|| symbol.clone());
    let logo = stock_logo_url(&symbol);
    Some(Quote {
        id: fallback_symbol.to_string(),
        symbol,
        name,
        price,
        change_pct,
        currency: meta.currency.unwrap_or_else(|| "USD".into()),
        info: {
            let mut a = vec![];
            if let Some(m) = raw.pointer("/chart/result/0/meta") {
                for (label, key) in [
                    ("Day high", "regularMarketDayHigh"),
                    ("Day low", "regularMarketDayLow"),
                    ("Volume", "regularMarketVolume"),
                    ("Previous close", "chartPreviousClose"),
                    ("52 week high", "fiftyTwoWeekHigh"),
                    ("52 week low", "fiftyTwoWeekLow"),
                    ("Market cap", "marketCap"),
                ] {
                    if let Some(v) = m.get(key).and_then(Value::as_f64).filter(|v| v.is_finite()) {
                        a.push((label.into(), crate::expr::display_num(v)));
                    }
                }
                for (label, key) in [
                    ("Exchange", "exchangeName"),
                    ("Instrument", "instrumentType"),
                ] {
                    if let Some(v) = m.get(key).and_then(Value::as_str) {
                        a.push((label.into(), v.into()));
                    }
                }
                if let Some(v) = m.get("regularMarketTime").and_then(Value::as_f64) {
                    a.push(("Updated (UTC)".into(), crate::app::fmt_ts(v, true)));
                }
            }
            a
        },
        logo,
        from_search: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crypto_parser() {
        let j = r#"[{"id":"bitcoin","symbol":"btc","name":"Bitcoin","image":"https://img/btc.png","current_price":55000.0,"price_change_percentage_24h":1.25,"market_cap":1e12,"total_volume":3e10,"last_updated":"2026-10-31T18:00:00.000Z"}]"#;
        let q = parse_crypto(j);
        assert_eq!(q[0].symbol, "BTC");
        assert_eq!(q[0].price, 55000.0);
        assert_eq!(q[0].change_pct, Some(1.25));
        assert_eq!(q[0].currency, "EUR");
        assert_eq!(q[0].logo.as_deref(), Some("https://img/btc.png"));
        assert!(!q[0].from_search);
    }
    #[test]
    fn search_parser() {
        let j = r#"{"quotes":[{"symbol":"NESN.SW","quoteType":"EQUITY","shortname":"Nestle SA","exchange":"SWX"},{"symbol":"BTC-USD","quoteType":"CRYPTOCURRENCY","longname":"Bitcoin USD","exchange":"CCC"},{"symbol":"X1","quoteType":"OPTION","shortname":"skip me"}]}"#;
        let r = parse_search(j);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].symbol, "NESN.SW");
        assert_eq!(r[0].name, "Nestle SA");
        assert_eq!(r[1].kind, "CRYPTOCURRENCY");
        assert_eq!(urlencode("novo nordisk"), "novo%20nordisk");
    }
    #[test]
    fn cg_search_parser() {
        let j = r#"{"coins":[{"id":"solana","symbol":"sol","name":"Solana","large":"https://img/sol.png"}]}"#;
        let r = parse_cg_search(j);
        assert_eq!(r[0].0, "solana");
        assert_eq!(r[0].1, "SOL");
        assert_eq!(r[0].3.as_deref(), Some("https://img/sol.png"));
    }
    #[test]
    fn stock_logos() {
        assert!(stock_logo_url("AAPL").unwrap().contains("apple.com"));
        assert!(stock_logo_url("UNKNOWN").is_none());
    }
    #[test]
    fn invalid_stock_price_is_not_shown() {
        let j = r#"{"chart":{"result":[{"meta":{"regularMarketPrice":-1,"currency":"USD"}}]}}"#;
        assert!(parse_stock(j, "AAPL").is_none());
    }
    #[test]
    fn history_parsers() {
        let c = parse_history(
            MarketKind::Crypto,
            r#"{"prices":[[1000000,5.0],[2000000,6.5]]}"#,
        );
        assert_eq!(c, vec![(1000.0, 5.0), (2000.0, 6.5)]);
        let y = r#"{"chart":{"result":[{"timestamp":[1,2,3],"indicators":{"quote":[{"close":[1.0,null,3.0]}]}}]}}"#;
        assert_eq!(
            parse_history(MarketKind::Stocks, y),
            vec![(1.0, 1.0), (3.0, 3.0)]
        );
    }
    #[test]
    fn yahoo_parser() {
        let j = r#"{"chart":{"result":[{"meta":{"regularMarketPrice":200.0,"chartPreviousClose":190.0,"currency":"USD","symbol":"AAPL","shortName":"Apple Inc."}}]}}"#;
        let q = parse_stock(j, "AAPL").unwrap();
        assert_eq!(q.symbol, "AAPL");
        assert_eq!(q.name, "Apple Inc.");
        assert!((q.change_pct.unwrap() - 5.2631578947).abs() < 1e-9);
    }
}
