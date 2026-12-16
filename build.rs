// Gives the Windows .exe its icon (Explorer, taskbar, shortcuts).
fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let r = embed_resource::compile("assets/app.rc", embed_resource::NONE);
        if let Err(e) = r.manifest_optional() {
            println!("cargo:warning=no icon embedded: {e}");
        }
    }
}
