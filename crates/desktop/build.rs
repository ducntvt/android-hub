fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/android-hub.ico");
        println!("cargo:rerun-if-changed=assets/windows.rc");
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        let gnu = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu");
        let resource = out.join(if gnu { "icon.o" } else { "icon.res" });
        let status = if gnu {
            // Prefer static C++ archives over import libraries for portable builds.
            let arm = std::env::var("TARGET").as_deref() == Ok("aarch64-pc-windows-gnullvm");
            let (cxx, windres, libraries) = if arm {
                (
                    "aarch64-w64-mingw32-clang++",
                    "aarch64-w64-mingw32-windres",
                    ["libc++.a", "libc++abi.a", "libunwind.a"],
                )
            } else {
                let (cxx, windres) = if cfg!(windows) {
                    ("g++", "windres")
                } else {
                    ("x86_64-w64-mingw32-g++", "x86_64-w64-mingw32-windres")
                };
                (cxx, windres, ["libstdc++.a", "libwinpthread.a", "libgcc.a"])
            };
            for name in libraries {
                let output = std::process::Command::new(cxx)
                    .arg(format!("-print-file-name={name}"))
                    .output()
                    .expect("MinGW C++ compiler");
                let path = String::from_utf8(output.stdout).unwrap();
                std::fs::copy(path.trim(), out.join(name)).expect("MinGW static archive");
            }
            println!("cargo:rustc-link-search=native={}", out.display());
            println!("cargo:rustc-link-arg=-static");
            std::process::Command::new(windres)
                .args(["assets/windows.rc", "-O", "coff", "-o"])
                .arg(&resource)
                .status()
        } else {
            std::process::Command::new("rc.exe")
                .args(["/nologo", "/fo"])
                .arg(&resource)
                .arg("assets/windows.rc")
                .status()
        };
        assert!(
            status
                .expect("Windows resource compiler required")
                .success()
        );
        println!("cargo:rustc-link-arg={}", resource.display());
    }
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
