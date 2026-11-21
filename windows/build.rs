fn main() {
    let target = std::env::var("TARGET").unwrap_or_default();
    if target.contains("windows") {
        // WebView2's static loader calls the registry and ETW, both in advapi32.
        println!("cargo:rustc-link-lib=advapi32");
    }
}
