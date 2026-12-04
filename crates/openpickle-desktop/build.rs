fn main() {
    println!("cargo:rerun-if-changed=macos/asweb.h");
    println!("cargo:rerun-if-changed=macos/asweb.m");
    println!("cargo:rerun-if-changed=macos/dockicon.h");
    println!("cargo:rerun-if-changed=macos/dockicon.m");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        cc::Build::new()
            .file("macos/asweb.m")
            .include("macos")
            .flag("-fobjc-arc")
            .compile("openpickle_asweb");
        cc::Build::new()
            .file("macos/dockicon.m")
            .include("macos")
            .flag("-fobjc-arc")
            .compile("openpickle_dockicon");
        for framework in ["AuthenticationServices", "AppKit", "Foundation"] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
    }
    println!("cargo:rerun-if-changed=windows/OpenPickle.rc");
    println!("cargo:rerun-if-changed=windows/OpenPickle.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("windows/OpenPickle.rc", embed_resource::NONE)
            .manifest_optional()
            .unwrap();
    }
}
