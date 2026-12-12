// Renders app screens to PNG for visual checks. Usage: screens OUT.png WxH [dark] actions...
// actions: key:<k> nav:<screen> sci theme:<n> photo:<file>
use calculator::app::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (w, h) = { let p: Vec<u32> = a[2].split('x').map(|v| v.parse().unwrap()).collect(); (p[0], p[1]) };
    let d = std::env::var("D").ok().and_then(|v|v.parse().ok()).unwrap_or(1.75f32);
    let mut app = App::default();
    for s in &a[3..] {
        if let Some(k) = s.strip_prefix("key:") { app.handle(&Action::Key(k.into())); }
        else if s == "pie" { app.stats_pie=true; }
        else if s == "edit" { app.handle(&Action::EditCursor(2)); }
        else if s == "sci" { app.handle(&Action::ToggleSci); }
        else if s == "dark" { app.s.theme = 2; }
        else if s == "longpress" { app.handle(&Action::DisplayLongPress); }
        else if let Some(t) = s.strip_prefix("toast:") { app.toast = Some(t.into()); }
        else if let Some(t) = s.strip_prefix("banner:") { app.banner = Some(t.into()); }
        else if let Some(f) = s.strip_prefix("photo:") {
            let img = calculator::ocr::prepare(image::open(f).unwrap());
            PHOTO_SRC_W.store(img.width(), std::sync::atomic::Ordering::Relaxed);
            app.photo = App::photo_result(img); app.screen = Screen::Photo;
        }
        else if let Some(n) = s.strip_prefix("nav:") {
            let sc = match n { "quiz" => Screen::Quiz, "markets" => Screen::Markets, "formulas" => Screen::Formulas, "stats" => Screen::StatsCharts, "market" => Screen::MarketDetail, "new" => Screen::WhatsNew, "history" => Screen::History, "vat" => Screen::Vat, "conv" => Screen::Converter, "settings" => Screen::Settings, "photo" => Screen::Photo, "games" => Screen::Games, "prog" => Screen::Prog, "cheat" => Screen::Cheat, "pick" => Screen::PickUnit { from: true }, _ => Screen::Calc };
            app.handle(&Action::Nav(sc));
        }
        else if let Some(n) = s.strip_prefix("tool:") { app.handle(&Action::OpenTool(n.parse().unwrap())); }
        else if let Some(n) = s.strip_prefix("mode:") { app.handle(&Action::ToolMode(n.parse().unwrap())); }
        else if let Some(n) = s.strip_prefix("focus:") { app.handle(&Action::Focus(n.parse().unwrap())); }
        else if let Some(k) = s.strip_prefix("fk:") { for c in k.split('_') { let c: &'static str = Box::leak(c.to_string().into_boxed_str()); app.handle(&Action::FormKey(c)); } }
        else if s == "tools" { app.handle(&Action::Nav(Screen::Tools)); }
        else if let Some(t) = s.strip_prefix("ask:") { app.handle(&Action::Nav(Screen::Ask)); app.ask_text = t.replace('_', " "); app.nano = "unavailable".into(); let e = calculator::expr::text_to_expr(&app.ask_text).map(|e| (e, 0u8)); app.ask_result(e); }
        else if let Some(n) = s.strip_prefix("scroll:") { app.scroll = n.parse().unwrap(); }
        else if let Some(n) = s.strip_prefix("game:") { app.handle(&Action::GameNav(n.parse().unwrap())); }
        else if let Some(n) = s.strip_prefix("gm:") { app.handle(&Action::GameMove(n.parse().unwrap())); }
        else if let Some(n) = s.strip_prefix("gtap:") { app.handle(&Action::GameTap(n.parse().unwrap())); }
        else if let Some(n) = s.strip_prefix("gt:") { for _ in 0..n.parse().unwrap_or(1) { app.handle(&Action::Tick); } }
        else if let Some(n) = s.strip_prefix("pk:") { for c in n.split('_') { let c: &'static str = Box::leak(c.to_string().into_boxed_str()); app.handle(&Action::ProgKey(c)); } }
        else if s == "whatsnew" { app.whats_new = true; }
        else if let Some(t) = s.strip_prefix("hist:") {
            let (expr, result) = t.split_once('|').unwrap_or((t, "…"));
            app.s.history.insert(0, HistItem::new(expr.replace('_', " "), result.into(), None));
        }
        else if s == "crash" { app.crash = Some("Java error (main, 2.3.0.0):\njava.lang.RuntimeException: Unable to start activity ComponentInfo{com.example.androidcalculator.rust/android.app.NativeActivity}: java.lang.IllegalArgumentException: Unable to find native library main using classloader: PathClassLoader[DexPathList[[zip file \"/data/app/~~abc/base.apk\"],nativeLibraryDirectories=[/data/app/~~abc/lib/arm64, /system/lib64]]]\n\tat android.app.NativeActivity.onCreate(NativeActivity.java:164)\n\tat android.app.Activity.performCreate(Activity.java:8960)\n\tat android.app.Activity.performCreate(Activity.java:8938)\n\tat android.app.Instrumentation.callActivityOnCreate(Instrumentation.java:1526)\n\tat android.app.ActivityThread.performLaunchActivity(ActivityThread.java:4262)\n\tat android.app.ActivityThread.handleLaunchActivity(ActivityThread.java:4467)\n\tat android.app.servertransaction.LaunchActivityItem.execute(LaunchActivityItem.java:222)\n\tat android.app.servertransaction.TransactionExecutor.executeNonLifecycleItem(TransactionExecutor.java:133)\n\tat android.app.servertransaction.TransactionExecutor.executeLifecycleItemSequence(TransactionExecutor.java:103)".repeat(3)); }
        else if s == "onehand" { app.s.one_hand = 1; }
        else if s == "graph" { app.handle(&Action::Nav(Screen::Graph)); }
        else if let Some(l) = s.strip_prefix("lang:") { app.s.lang = l.parse().unwrap(); app.apply_lang(); }
        else if let Some(f) = s.strip_prefix("gf:") { app.handle(&Action::Nav(Screen::Graph)); app.dialog_result(6, &f.replace('_', " ").replace('|', "\n")); }
        else if let Some(f) = s.strip_prefix("steps:") { app.steps_src = calculator::expr::tokenize_edit(&f.replace('_', " ")); app.screen = Screen::Steps; }
        else if let Some(c) = s.strip_prefix("cat:") { app.handle(&Action::ConvCat(c.parse().unwrap())); }
    }
    if app.screen == Screen::Quiz { app.handle(&Action::QuizMode(0)); }
    if app.screen == Screen::Formulas { app.dialog_result(3,"Rectangle area\nwidth*height");app.dialog_result(3,"Kinetic energy\nmass*speed^2/2"); }
    if app.screen == Screen::StatsCharts { app.stats_data=vec![4.,8.,6.,10.]; }
    if app.screen == Screen::MarketDetail {
        app.market_sel=calculator::market::parse_crypto(r#"[{"id":"bitcoin","symbol":"btc","name":"Bitcoin","image":"","current_price":62123.45,"price_change_percentage_24h":2.12,"market_cap":1200000000000.0,"total_volume":30000000000.0,"last_updated":"2026-10-31T18:00:00.000Z"}]"#).first().cloned();
        app.market_hist=(0..50).map(|i|(1791980000.+i as f64*900.,62000.+(i as f64*0.25).sin()*200.)).collect(); app.market_point=25;
        app.s.fav_markets.push(calculator::portfolio::FavMarket::new("ethereum","ETH","Ethereum",false,None));
    }
    if app.screen == Screen::Markets {
        app.market_quotes=calculator::market::parse_crypto(r#"[{"id":"bitcoin","symbol":"btc","name":"Bitcoin","image":"","current_price":62123.45,"price_change_percentage_24h":2.12,"market_cap":1.2e12,"total_volume":3e10,"last_updated":"2026-10-31T18:00:00.000Z"},{"id":"ethereum","symbol":"eth","name":"Ethereum","image":"","current_price":3245.1,"price_change_percentage_24h":-1.05,"market_cap":3e11,"total_volume":1e10,"last_updated":"2026-10-31T18:00:00.000Z"}]"#);
        app.fav_quotes=app.market_quotes.clone();
        let mut f=calculator::portfolio::FavMarket::new("bitcoin","BTC","Bitcoin",false,None); f.amount=0.5;
        app.s.fav_markets=vec![f];
        app.global_stats=Some((17555,1314));
        app.market_results=calculator::market::parse_search(r#"{"quotes":[{"symbol":"NESN.SW","quoteType":"EQUITY","shortname":"Nestle SA","exchange":"SWX"}]}"#);
        app.market_search="nestle".into();
        app.alert_hits=vec!["ETH: <= 3000".into()];
    }
    if app.s.rates.is_none() { app.s.rates = calculator::convert::parse_ecb("<Cube time='2026-09-24'><Cube currency='USD' rate='1.1367'/><Cube currency='GBP' rate='0.85986'/></Cube>"); }
    let fonts = calculator::draw::Fonts::new();
    let frame = app.build(w as f32, h as f32, d);
    let mut px = vec![0u8; (w * h * 4) as usize];
    let mut cv = calculator::draw::Canvas { px: &mut px, w: w as usize, h: h as usize, stride: w as usize };
    draw(&app, &frame, &fonts, &mut cv, d, None);
    image::save_buffer(&a[1], &px, w, h, image::ExtendedColorType::Rgba8).unwrap();
}
