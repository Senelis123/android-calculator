//! Starred markets (favorites), optional held amounts (portfolio value), price alerts
//! and "how much of it exists in the world" stats.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FavMarket {
    /// CoinGecko id (crypto) or Yahoo symbol (stocks and searched assets).
    pub id: String,
    pub symbol: String,
    pub name: String,
    /// true = quotes and history come from Yahoo Finance, false = CoinGecko.
    pub yahoo: bool,
    /// Amount the user holds; 0 means "not set" (a plain favorite).
    #[serde(default)]
    pub amount: f64,
    #[serde(default)]
    pub logo: Option<String>,
}

impl FavMarket {
    pub fn new(id: &str, symbol: &str, name: &str, yahoo: bool, logo: Option<String>) -> Self {
        FavMarket {
            id: id.into(),
            symbol: symbol.into(),
            name: name.into(),
            yahoo,
            amount: 0.0,
            logo,
        }
    }
    pub fn matches(&self, id: &str, yahoo: bool) -> bool {
        self.id == id && self.yahoo == yahoo
    }
}

pub fn find(favs: &[FavMarket], id: &str, yahoo: bool) -> Option<usize> {
    favs.iter().position(|f| f.matches(id, yahoo))
}

/// Stars or unstars an asset. Returns true when it is starred after the call.
pub fn toggle(favs: &mut Vec<FavMarket>, f: FavMarket) -> bool {
    match find(favs, &f.id, f.yahoo) {
        Some(i) => {
            favs.remove(i);
            false
        }
        None => {
            favs.push(f);
            true
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Alert {
    /// Quote id (as in FavMarket).
    pub id: String,
    pub symbol: String,
    pub yahoo: bool,
    /// true triggers when price >= target, false when price <= target.
    pub above: bool,
    pub target: f64,
}

/// Parses an alert like ">4500" or "<0.05" (no sign = above).
pub fn parse_alert(text: &str, id: &str, symbol: &str, yahoo: bool) -> Result<Alert, &'static str> {
    let t = text.trim();
    let (above, num) = match t.as_bytes().first() {
        Some(b'>') => (true, &t[1..]),
        Some(b'<') => (false, &t[1..]),
        _ => (true, t),
    };
    let target: f64 = num.trim().replace(',', ".").parse().map_err(|_| "Use e.g. >4500 or <0.05")?;
    if !target.is_finite() || target <= 0.0 {
        return Err("Target price must be positive");
    }
    Ok(Alert {
        id: id.into(),
        symbol: symbol.into(),
        yahoo,
        above,
        target,
    })
}

/// Alerts whose condition the given prices satisfy. `price(id, yahoo) -> Some(value)`.
pub fn triggered<'a>(
    alerts: &'a [Alert],
    price: &impl Fn(&str, bool) -> Option<f64>,
) -> Vec<&'a Alert> {
    alerts
        .iter()
        .filter(|a| {
            price(&a.id, a.yahoo)
                .map(|p| if a.above { p >= a.target } else { p <= a.target })
                .unwrap_or(false)
        })
        .collect()
}

/// Total held value in EUR: amount x price; USD prices are converted with usd_per_eur (1 EUR = x USD).
/// Items: (amount, price, price_is_usd). Amounts of 0 are skipped.
pub fn total_eur(items: &[(f64, f64, bool)], usd_per_eur: f64) -> f64 {
    items
        .iter()
        .filter(|(a, _, _)| *a > 0.0)
        .map(|(a, p, usd)| a * if *usd && usd_per_eur > 0.0 { p / usd_per_eur } else { *p })
        .sum()
}

/// Live worldwide stats from CoinGecko's /global: (active cryptocurrencies, exchanges).
pub fn parse_global(json: &str) -> Option<(u64, u64)> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let d = v.get("data")?;
    let cryptos = d.get("active_cryptocurrencies")?.as_u64()?;
    let markets = d.get("markets").and_then(|m| m.as_u64()).unwrap_or(0);
    Some((cryptos, markets))
}

/// Listed companies worldwide, World Federation of Exchanges 2024 figure (static, updated per release).
pub const STOCKS_WORLDWIDE: u64 = 55_000;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_toggle() {
        let mut favs = vec![];
        assert!(toggle(&mut favs, FavMarket::new("bitcoin", "BTC", "Bitcoin", false, None)));
        assert!(find(&favs, "bitcoin", false).is_some());
        assert!(!toggle(&mut favs, FavMarket::new("bitcoin", "BTC", "Bitcoin", false, None)));
        assert!(favs.is_empty());
    }

    #[test]
    fn alert_parsing_and_trigger() {
        let a = parse_alert(">4500", "AAPL", "AAPL", true).unwrap();
        assert!(a.above && (a.target - 4500.0).abs() < 1e-9);
        let b = parse_alert("<0,05", "bitcoin", "BTC", false).unwrap();
        assert!(!b.above);
        assert!(parse_alert("abc", "x", "x", true).is_err());
        assert!(parse_alert(">-5", "x", "x", true).is_err());
        let price = |id: &str, _: bool| if id == "AAPL" { Some(4600.0) } else { Some(0.04) };
        let alerts = [a, b];
        let hits = triggered(&alerts, &price);
        assert_eq!(hits.len(), 2);
    }

    #[test]
    fn portfolio_total_converts_usd() {
        // 2 x 100 EUR + 10 x 230 USD at 1 EUR = 1.15 USD => 200 + 2000 = 2200 EUR
        let t = total_eur(&[(2.0, 100.0, false), (10.0, 230.0, true), (0.0, 5.0, false)], 1.15);
        assert!((t - 2200.0).abs() < 1e-6, "{t}");
    }

    #[test]
    fn global_stats() {
        let g = parse_global(r#"{"data":{"active_cryptocurrencies":17555,"markets":1314}}"#).unwrap();
        assert_eq!(g, (17555, 1314));
        assert!(parse_global("{}").is_none());
    }
}
