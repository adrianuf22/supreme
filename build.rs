// Gives supreme.exe its icon (Explorer, taskbar, Alt+Tab) on Windows targets.
// The resource is prebuilt by scripts/make-icons.sh, so no resource compiler is
// needed at build time; the linker takes the .res file as an input.
fn main() {
    let res = "assets/windows/supreme.res";
    println!("cargo:rerun-if-changed={res}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        println!("cargo:rustc-link-arg-bins={dir}/{res}");
    }
}
