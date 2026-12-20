fn main() {
    println!("cargo:rerun-if-changed=src/reopen.m");
    println!("cargo:rerun-if-changed=src/reopen_test.m");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        cc::Build::new()
            .file("src/reopen.m")
            .file("src/reopen_test.m")
            .flag("-fobjc-arc")
            .compile("reopen");
    }
}
