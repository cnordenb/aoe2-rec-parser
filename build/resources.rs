fn main() {
    println!("cargo::rerun-if-changed=assets/aoe2-rec-parser.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/aoe2-rec-parser.ico");
        resource.compile().expect("the icon could not be put into the program file");
    }
}
