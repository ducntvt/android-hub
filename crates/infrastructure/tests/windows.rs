//! Windows integration tests use synthetic SDK metadata and an isolated data root.
#[cfg(not(windows))]
fn main() {}
#[cfg(windows)]
fn main() {
    windows::run()
}
#[cfg(windows)]
mod windows {
    use std::{env, process::Command, time::Duration};
    pub fn run() {
        // Exercise the same multi-process launch path as the desktop binary.
        let exe = env::current_exe().unwrap();
        let args = env::args().skip(1).collect::<Vec<_>>();
        if args.first().is_some_and(|s| s == "--windows-engine") {
            return android_hub_infrastructure::run_windows_engine().unwrap();
        }
        if args.first().is_some_and(|s| s == "--live") {
            if let Err(reason) = live() {
                eprintln!("Windows live check failed: {reason}");
                std::process::exit(1);
            }
            return;
        }
        let sdk = exe.parent().unwrap().parent().unwrap();
        match exe.file_name().unwrap().to_str().unwrap() {
            "emulator.exe" => {
                assert!(args.windows(2).any(|a| a == ["-avd", "hub-test"]));
                assert!(args.windows(2).any(|a| a == ["-grpc", "8664"]));
                assert!(args.iter().any(|a| a == "-grpc-use-token"));
                let status = Command::new(exe.with_file_name("qemu-system-x86_64-headless.exe"))
                    .status()
                    .unwrap();
                assert!(status.success());
            }
            "qemu-system-x86_64-headless.exe" => {
                for _ in 0..300 {
                    if sdk.join("stop").exists() {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
                panic!("QEMU fixture timed out")
            }
            "adb.exe" => {
                assert!(args.starts_with(&[
                    "-s".to_owned(),
                    "emulator-5664".to_owned(),
                    "emu".to_owned()
                ]));
                match args[3].as_str() {
                    "avd" => println!("hub-test"),
                    "kill" => fs::write(sdk.join("stop"), "stopped").unwrap(),
                    _ => panic!("Unexpected ADB request"),
                }
            }
            _ => {
                windows_catalog_and_consent();
                println!("Windows SDK catalog and consent passed");
                registry_image_backup_and_tamper_detection();
                println!(
                    "Windows registry, engine ownership, backup, restore and tamper checks passed"
                );
            }
        }
    }

    use android_hub_domain::{AndroidVersion, Profile};
    use android_hub_infrastructure::{Backend, SdkPlan, android_image_catalog};
    use std::{collections::BTreeSet, fs, path::PathBuf};

    /// Explicit hardware qualification. Never point the runner at an existing Hub root.
    fn live() -> Result<(), String> {
        use android_hub_infrastructure::display::{Input, Session};
        let root = PathBuf::from(env::var_os("ANDROID_HUB_ROOT").ok_or("Set a new QA root")?);
        if !root.is_absolute() {
            return Err("Use an absolute QA path".into());
        }
        fs::create_dir(&root).map_err(|e| format!("Need a fresh QA directory: {e}"))?;
        println!("QA directory: {}", root.display());
        let b = Backend::new(root)?;
        b.initialize()?;
        println!("Checking WHPX in SDK {}", b.sdk.display());
        let accel = Command::new(b.sdk.join("emulator/emulator.exe"))
            .arg("-accel-check")
            .output()
            .map_err(|e| format!("Cannot run emulator.exe -accel-check: {e}"))?;
        if !accel.status.success() || !String::from_utf8_lossy(&accel.stdout).contains("WHPX") {
            return Err("WHPX unavailable".into());
        }
        println!("Checking Java and SDK tools");
        b.probe_sdk_tools(&b.java_home()?)?;
        println!("Creating a fresh Android virtual device");
        let created = b
            .create_with(android_hub_domain::CreateRequest::suggested(&[]))
            .map_err(|e| e.message)?;
        let profile = created.profile;
        println!("Starting emulator and waiting up to 240 seconds for boot and display");
        let state = b.start(&profile.id)?;
        let pid = state
            .runtime
            .get(&profile.id)
            .and_then(|r| r.pid)
            .ok_or("Missing engine PID")?;
        let result = tokio::runtime::Runtime::new()
            .map_err(|e| e.to_string())
            .and_then(|runtime| {
                runtime.block_on(async {
                    let session = Session::open_after_start(b.clone(), profile.clone(), pid);
                    let mut boot = false;
                    let mut last_error = String::new();
                    let start = std::time::Instant::now();
                    while start.elapsed() < Duration::from_secs(240) {
                        if !boot {
                            match b.observe_boot(&profile, pid).await {
                                Ok(v) => boot = v.completed,
                                Err(e) => last_error = e,
                            }
                        }
                        let (frame, error, _) = session.take_frame();
                        if let Some(e) = error {
                            last_error = e;
                        }
                        if let Some(frame) = frame
                            && boot
                            && session.input_generation().is_some()
                        {
                            println!(
                                "ADB ready, authenticated frame {}x{}",
                                frame.width, frame.height
                            );
                            session.send(Input::Rotate)?;
                            let portrait = frame.width < frame.height;
                            for _ in 0..100 {
                                tokio::time::sleep(Duration::from_millis(150)).await;
                                if session
                                    .take_frame()
                                    .0
                                    .is_some_and(|f| (f.width < f.height) != portrait)
                                {
                                    return Ok(());
                                }
                            }
                            return Err("Rotation was not observed".into());
                        }
                        tokio::time::sleep(Duration::from_millis(500)).await;
                    }
                    Err(format!("Boot or display timeout: {last_error}"))
                })
            });
        let install = result.and_then(|_| {
            if let Some(path) = env::var_os("ANDROID_HUB_TEST_APK") {
                b.install_apk(&profile.id, pid, &PathBuf::from(path))?;
                println!("APK installation passed");
            }
            Ok(())
        });
        b.stop_session(&profile.id, pid)?;
        install?;
        println!("WHPX, emulator boot, ADB, gRPC rotation and shutdown passed");
        Ok(())
    }

    fn windows_catalog_and_consent() {
        let tools = SdkPlan::common_tools().unwrap();
        assert!(tools.approved_packages(&BTreeSet::new()).is_err());
        for i in 0..3 {
            let url = &tools.archive(i).unwrap().url;
            assert!(url.contains("win"), "{url}");
        }
        assert_eq!(SdkPlan::bundled().unwrap().summaries().len(), 4);
        assert_eq!(android_image_catalog().unwrap().len(), 5);
        for v in AndroidVersion::ALL {
            assert_eq!(SdkPlan::for_image(v).unwrap().image_version(), Some(v));
            assert!(v.package().ends_with(";x86_64"));
            assert_eq!(
                AndroidVersion::from_package(&v.package().replace("x86_64", "arm64-v8a")),
                None
            );
        }
    }

    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn registry_image_backup_and_tamper_detection() {
        let path = std::env::temp_dir().join(format!(
            "Android Hub kiểm tra {}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&path).unwrap();
        let _guard = Temp(path.clone());
        let b = Backend {
            root: path.join("Data"),
            sdk: path.join("SDK"),
        };
        assert!(b.initialize().unwrap().profiles.is_empty());
        assert!(b.creation_environment().components.is_err());
        let version = AndroidVersion::Android16;
        let dir = b.sdk.join(version.directory());
        fs::create_dir_all(&dir).unwrap();
        for name in [
            "system.img",
            "vendor.img",
            "ramdisk.img",
            "kernel-ranchu",
            "encryptionkey.img",
            "userdata.img",
        ] {
            fs::write(dir.join(name), name).unwrap();
        }
        fs::write(dir.join("source.properties"),"Pkg.Revision=7\r\nPkg.Dependencies=emulator#35.4.9\r\nAndroidVersion.ApiLevel=36\r\nSystemImage.Abi=x86_64\r\nSystemImage.TagId=google_apis_playstore\r\nAddon.VendorId=google\r\n").unwrap();
        fs::create_dir_all(b.sdk.join("emulator")).unwrap();
        fs::write(
            b.sdk.join("emulator/source.properties"),
            "Pkg.Revision=37.2.13\r\n",
        )
        .unwrap();
        assert_eq!(b.creation_environment().image.unwrap(), Some([7, 0, 0]));
        let p = Profile::standard("hub-test".into(), "Test".into(), 5664);
        let avd = b.root.join("emulator-avds/hub-test.avd");
        fs::create_dir_all(&avd).unwrap();
        fs::write(avd.join("userdata-qemu.img"), b"QA disk").unwrap();
        fs::write(
            avd.join("config.ini"),
            format!(
                "image.sysdir.1={}\\\r\nabi.type=x86_64\r\ntarget=android-36\r\n",
                version.directory().replace('/', "\\")
            ),
        )
        .unwrap();
        fs::write(
            b.root.join("emulator-avds/hub-test.ini"),
            "target=android-36\r\n",
        )
        .unwrap();
        fs::write(
            b.root.join("hub-profiles.json"),
            serde_json::to_vec(&vec![p]).unwrap(),
        )
        .unwrap();
        let state = b.initialize().unwrap();
        assert!(state.runtime.is_empty());
        assert_eq!(state.profiles[0].image.as_ref().unwrap().version, version);
        fs::create_dir_all(b.sdk.join("platform-tools")).unwrap();
        for file in [
            "emulator/emulator.exe",
            "emulator/qemu-system-x86_64-headless.exe",
            "platform-tools/adb.exe",
        ] {
            fs::copy(env::current_exe().unwrap(), b.sdk.join(file)).unwrap();
        }
        let state = b.start("hub-test").unwrap();
        let pid = state.runtime["hub-test"].pid.unwrap();
        assert!(b.stop_session("hub-test", pid + 1).is_err());
        assert!(b.backup("hub-test").is_err());
        assert!(b.stop_session("hub-test", pid).unwrap().runtime.is_empty());
        assert!(b.sdk.join("stop").is_file());
        let backup = b.backup("hub-test").unwrap();
        b.verify_restore_backup("hub-test", &backup).unwrap();
        let digest = b.backup_manifest_digest(&backup).unwrap();
        fs::write(avd.join("userdata-qemu.img"), b"changed guest data").unwrap();
        assert!(b.restore("hub-test", &backup, "incorrect digest").is_err());
        b.restore("hub-test", &backup, &digest).unwrap();
        assert_eq!(fs::read(avd.join("userdata-qemu.img")).unwrap(), b"QA disk");
        fs::write(backup.join("payload/config.ini"), "changed").unwrap();
        assert!(b.verify_backup(&backup).is_err());
        assert!(b.disk_usage().is_ok());
    }
}
