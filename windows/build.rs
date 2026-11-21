fn main() {
    let target = std::env::var("TARGET").unwrap_or_default();
    if !target.contains("windows") {
        return;
    }
    // WebView2's static loader calls the registry and ETW, both in advapi32.
    println!("cargo:rustc-link-lib=advapi32");

    let manifest = std::path::Path::new("app.manifest");
    println!("cargo:rerun-if-changed=app.manifest");
    // MSVC accepts these flags. MinGW does not; that build still calls
    // SetProcessDpiAwarenessContext when the window opens.
    if target.contains("msvc") {
        if let Ok(path) = manifest.canonicalize() {
            println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
            println!("cargo:rustc-link-arg=/MANIFESTUAC:NO");
            let arg = format!("/MANIFESTINPUT:{}", path.display());
            println!("cargo:rustc-link-arg={arg}");
        }
    }
}
