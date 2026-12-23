fn main() {
    println!("cargo:rerun-if-changed=src/app/mirror/player.m");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        cc::Build::new()
            .file("src/app/mirror/player.m")
            .flag("-fobjc-arc")
            .flag("-fblocks")
            .flag("-mmacosx-version-min=15.0")
            .compile("mirror_player");
        for framework in ["AppKit", "AVFoundation", "CoreMedia", "QuartzCore"] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
    }
}
