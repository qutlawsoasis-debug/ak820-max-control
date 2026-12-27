fn main() {
    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut res = winres::WindowsResource::new();
            res.set_icon("assets/app_icon.ico");
            res.set("ProductName", "AK820 Control");
            res.set(
                "FileDescription",
                "AJAZZ AK820 MAX HE Configurator & Diagnostics",
            );
            res.set("LegalCopyright", "MIT License");
            if let Err(e) = res.compile() {
                println!("cargo:warning=winres skipped: {e}");
            }
        }
    }
    println!("cargo:rerun-if-changed=assets/app_icon.ico");
}
