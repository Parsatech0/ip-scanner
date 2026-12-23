fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/icon.ico");
            res.set("ProductName", "IP Scanner");
            res.set("FileDescription", "IP Scanner - clean / white IP finder");
            res.set("ProductVersion", env!("CARGO_PKG_VERSION"));
            res.set("FileVersion", env!("CARGO_PKG_VERSION"));
            res.set("LegalCopyright", "MIT License");
            if let Err(err) = res.compile() {
                // Not fatal: the app still builds, just without the embedded icon/version resource.
                println!("cargo:warning=winresource failed (icon/metadata skipped): {err}");
            }
        }
    }
}
