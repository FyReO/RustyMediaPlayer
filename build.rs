// Embeds the icon in the .exe (needs windres or rc.exe; the app still builds without them).
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let out = std::env::var("OUT_DIR").unwrap();
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let res = format!("{out}/icon.{}", if msvc { "res" } else { "o" });
    let done = if msvc { std::process::Command::new("rc.exe").args(["/nologo", "/fo", &res, "icon.rc"]).status() }
        else { std::process::Command::new("x86_64-w64-mingw32-windres").args(["icon.rc", "-O", "coff", "-o", &res]).status() };
    if done.is_ok_and(|s| s.success()) { println!("cargo:rustc-link-arg={res}"); }
}
