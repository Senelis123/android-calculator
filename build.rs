//! Links the Needle 2 engine (third_party/needle, Apache-2.0) into Android builds.
//! The model itself (needle2.cact) is embedded by src/needle.rs via include_bytes!.
fn main() {
    let target = std::env::var("TARGET").unwrap_or_default();
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let sub = match target.as_str() {
        "aarch64-linux-android" => "android-arm64",
        "armv7-linux-androideabi" => "android-armv7",
        _ => return,
    };
    println!("cargo:rustc-link-search=native={dir}/third_party/needle/{sub}");
    println!("cargo:rustc-link-lib=static=needle");
    for l in ["c++_static", "c++abi", "log", "android", "m", "dl"] {
        println!("cargo:rustc-link-lib={l}");
    }
    println!("cargo:rerun-if-changed=build.rs");
}
