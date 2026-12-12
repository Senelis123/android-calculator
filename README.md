# Android Calculator (Rust)

Rust rewrite of the original Java calculator (version 2.8.0.0). The app itself is Rust: it runs as an
Android `NativeActivity` (`android-activity` crate) and draws the UI itself. A small optional Java add-on
(`android/src/main/java`) adds what needs Android classes: home screen widgets (last result + starred market prices), quick settings tile,
floating calculator, voice input, text-to-speech/TalkBack announcements, background update check and
Gemini Nano (ML Kit GenAI Prompt API, on-device only). If an add-on feature is missing, the Rust app keeps working.

Features: basic calculator (same behavior as the Java app), operator precedence with live preview,
scientific mode (brackets, powers, roots, trig, logs, factorial, DEG/RAD), equations with x (linear and
quadratic), memory keys, history, VAT/tip calculator, unit, currency, cryptocurrency and stock converter (ECB rates plus market quotes),
solving a problem from a photo with on-device OCR (`ocrs`, no internet or API key), dark theme,
vibration, copy/paste, Lithuanian number format, landscape layout, auto-update from GitHub releases.
2.4: 7 languages (English default), more scientific functions, fractions, complex numbers, cubic
equations, inequalities, graphs, 16 tools (loan, salary, dates, statistics, matrices...), word problems
(Gemini Nano when the phone supports it, otherwise an offline reader), history search/notes/backup,
look settings (colors, contrast, sizes, one-hand mode, icon), beta update channel.

- `src/calc.rs` - basic calculator logic (1:1 port of the old `MainActivity.java`, with tests).
- `src/expr.rs` - expressions, equation solving, number formatting. `src/convert.rs` - units/currency.
- `src/ocr.rs` - photo text recognition (models in `models/`). `src/app.rs` - screens and state.
- `src/draw.rs` - drawing. `src/android.rs` - window, touch and Android services via JNI.
- `src/update.rs` - auto-updater (see below). Fonts: DejaVu Sans (bundled, free license).

## Auto-update

On every start the app asks GitHub for the latest release of `UPDATE_REPO`
(default `Senelis123/android-calculator`, set at build time). If its tag (e.g. `v2.2.0.1`) is newer than
the app version in `VERSION` and the release has an `.apk` file, a banner appears; tapping it
downloads the APK and opens Android's installer.

- The releases repo must be PUBLIC (the app has no GitHub token; private repos answer 404).
- Every release must be signed with the same key (`debug.keystore`), or Android refuses the update.
- Versions have four parts A.B.C.D: A = app version, B = very big update, C = small update, D = fix.
- To publish: change `VERSION` (e.g. 2.2.0.1), commit, then create tag `v2.2.0.1` (or a GitHub release with that tag).
  `.github/workflows/release.yml` builds and attaches the APK (needs the `KEYSTORE_BASE64` secret).

## Build

    rustup target add aarch64-linux-android armv7-linux-androideabi
    # needs JDK 17, Gradle 8.9+, ANDROID_HOME with platforms;android-35
    ANDROID_NDK=/path/to/ndk BUILD_TOOLS=/path/to/build-tools/35.0.0 ./build_apk.sh

Output: `build/calculator-rust.apk` (signed with `KEYSTORE` and `KEY_ALIAS`; local default is a debug key, arm64-v8a + armeabi-v7a, Android 6.0+).

Tests: `cargo test`. Screens on a PC: `cargo run --release --example screens -- out.png 1080x2400 nav:settings`.

## Market converter

The Markets screen shows informational cryptocurrency and stock quotes on demand; it clears prior values if a refresh fails and does not show cached prices. Cryptocurrency quotes come from CoinGecko; stock quotes use Yahoo Finance (query1, then query2 fallback). Stock quotes may be rate-limited or unavailable; prices can be delayed.

## 2.5.0.1

- Smarter offline word-problem solver (Lithuanian and English): discounts, percentages, speed/time/distance, averages, unit prices, geometry, fractions, sharing and multi-step stories.

## 2.5.0.0 additions

- Fixed stocks, high-contrast colours, What's New screen and safe-area insets; market detail screens with price charts; 6 scientific pages with many constants, functions and conversions; geometry, physics and chemistry tools; periodic table; constants list; step-by-step equation solutions; 3D surface graph.

## 2.4.0.0 additions

- Stocks and cryptocurrency quote screen (informational only), with refresh and 24h change.
- Angle and fuel-economy conversion.
- More expression/parser edge-case tests.
- Exact-fraction result toggle.
- CI checks for formatting, Clippy and tests.
- Releases from 2.4 onward use a dedicated release keystore in GitHub Actions and publish an APK SHA-256 checksum. Because 2.3.x was signed with a different key, Android cannot install 2.4 over 2.3.x: export any needed data, uninstall 2.3.x (which deletes local data), then install 2.4. Subsequent releases signed with the same new key can update normally.
- Market data may be delayed or rate-limited; the calculator does not provide trading recommendations.

### Release secrets

Configure these repository Actions secrets before publishing:
RELEASE_KEYSTORE_BASE64, RELEASE_KEYSTORE_PASSWORD, RELEASE_KEY_ALIAS.
Do not commit a production or release keystore to the repository.


## 2.10.0.0

- **Equation steps in your language**: step-by-step solutions (linear, quadratic, cubic, inequalities) are now translated into all app languages; they were English-only before.
- **Graph screen** now offers the most recent x-expression from the history (the fallback previously discarded what it found, so Graph was empty unless the expression was still on the display).
- **Photo solver** shows every solution of cubic equations (only x₁ and x₂ were shown).
- **Physics formulas**: the P = U·I mode asked for "Current" and "Resistance" while computing voltage × current; it now asks for Voltage and Current.
- **Quiz**: kinetic-energy questions could show a truncated (rounded-down) value as the correct answer; speeds are now even so every answer is exact.
- Long toast messages are measured and clamped instead of overflowing the screen.

## 2.9.0.0

- **On-device AI word problems**: the built-in Needle 2 model (45M parameters, Cactus Compute, Apache-2.0) understands word problems fully offline - it picks the expression and the calculator's own evaluator computes the answer. Follow-up questions and step-by-step solutions included.
- **Markets**: search any stock, ETF or crypto in the world (Yahoo Finance), star favorites, set held amounts for a portfolio total (EUR/USD), price alerts, logos, full price history (MAX), gainers/losers/A-Z sorting, compare two assets on one chart, and worldwide market counts (CoinGecko, live).
- Photo solver can hand a recognized problem straight to the AI.

Needle 2 model and engine: `third_party/needle` (Apache-2.0, license in `LICENSE-needle2`).

## 2.8.0.0

Reliability fixes (programmer mode and complex numbers): oversized input no longer wraps into another number,
unsupported bases are rejected, `5 AND 1 NOT =` uses the inverted operand, a division-by-zero error no longer queues
the next operation, zero and negative complex powers are handled, integer complex powers use fast exponentiation (up to 64).
11 new regression tests.

## 2.7.0.0

- Games: 2048, 15-puzzle, Tetris, Snake and Minesweeper (Tools → Games), with best scores saved.
- Programmer mode: hex, octal, binary, bitwise operations and shifts.
- Graph up to 3 functions at once, with numeric intersection points.
- Quiz: new physics and geometry modes, streaks and per-mode records.
- Photo solver now offers step-by-step solutions.
- Formula cheat sheet in Lithuanian and English.
- Weighted grade average tool.
- UI refresh: display card, pill chips, softer rounded keys, circular back button.
- Many new translations in all 7 languages; more of the UI is now translated.

## 2.6.0.2

- Fix: What's New no longer appears on every launch; the seen version is now saved immediately at startup.

## 2.6.0.1

- Back navigation remembers the origin screen, including Settings -> What's New -> Settings.
- Tap an expression to position a character cursor, including inside numbers. Insert/delete there. Long press still opens copy/paste.
- Drag stock/crypto charts to see the nearest recorded price and UTC time. Arrow buttons inspect every stored sample. This is sampled history, not tick-by-tick trading data.
- Market details show available cap, volume, day high/low, previous close, 52-week range, exchange and update time. CoinGecko simple-price supplies cap/volume but not daily highs/lows. Missing fields are not invented.
- Offline Quiz: arithmetic, equations and periodic-table questions, 10-question rounds, score and saved best scores.
- My formulas: save named formulas with variables, enter values and reuse them. Up to 50 formulas. Explicit multiplication, decimal point and DEG trig.
- Statistics charts: up to 60 values, bar/pie views, count, sum and mean. Negative values require bars.
- Share the current calculation or a history entry as a PNG through Android's share sheet. Recipient selection remains with the user.
- Existing Rust application state/rendering split into smaller modules for maintainability. No framework change.

Handwriting input is NOT included: a clean finger-stroke prototype was misread by the bundled printed-text OCR. A trained offline handwriting recognizer and real-device stroke tests are needed before shipping it.

Checks: Rust unit tests, Clippy, Android-target Rust checking and 720x1600 screen renders. Android dialog/keyboard and PNG share behavior still need device testing on the Poco C65. The new labels are English.

### 2.6.0.1 performance fix

- Reuse parsed fonts for expression cursor measurements instead of reloading both TTF files on each keypress.
- Fill opaque rectangle centers directly; keep rounded edges and all features unchanged.
- Release-mode host benchmark at 720x1600: layout plus drawing about 69 ms before, 3.7 ms after. This is not a Poco C65 latency measurement.
- Added regression tests for font reuse and pixel-equivalent rectangle fills.
- Reproduce: `cargo run --release --example perf`.
