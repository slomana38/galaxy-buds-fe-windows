fn main() {
    println!("cargo:rerun-if-changed=buds.ico");
    println!("cargo:rerun-if-changed=buds-fe.png");
    println!("cargo:rerun-if-changed=icon-256.png");
    println!("cargo:rerun-if-changed=glow.png");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("buds.ico");
        res.set("ProductName", "Galaxy Buds FE");
        res.set("FileDescription", "Samsung Galaxy Buds FE Kontrol Merkezi");
        res.compile().expect("failed to embed Windows icon resource");
    }
}
