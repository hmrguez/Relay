fn main() {
    println!("cargo:rerun-if-changed=src/accessibility.m");
    println!("cargo:rerun-if-changed=src/reopen.m");
    println!("cargo:rerun-if-changed=src/reopen_test.m");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rerun-if-changed=src/updates.m");
        println!("cargo:rerun-if-changed=src/sound.m");
        println!("cargo:rerun-if-changed=src/clipboard.m");
        println!("cargo:rerun-if-changed=src/thumbnail.m");
        println!("cargo:rustc-link-lib=framework=ImageIO");
        cc::Build::new()
            .file("src/updates.m")
            .file("src/sound.m")
            .file("src/clipboard.m")
            .file("src/thumbnail.m")
            .file("src/accessibility.m")
            .file("src/reopen.m")
            .file("src/reopen_test.m")
            .flag("-fobjc-arc")
            .compile("reopen");
    }
}
