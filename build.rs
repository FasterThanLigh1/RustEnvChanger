fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=app.ico");
    // Does nothing on macOS. GPUI loads icon 1 for its windows.
    embed_resource::compile("app.rc", embed_resource::NONE).manifest_optional().expect("app.rc must compile");
}
