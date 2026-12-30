#![cfg_attr(windows, windows_subsystem = "windows")]
mod app;
mod appearance;
mod data_root;
mod emulator_audio;
mod i18n;
mod quit;
#[cfg_attr(windows, path = "windows_updater.rs")]
mod updater;

fn main() -> iced::Result {
    #[cfg(windows)]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--windows-engine")) {
        if let Err(e) = android_hub_infrastructure::run_windows_engine() {
            eprintln!("{e}");
            std::process::exit(1)
        }
        return Ok(());
    }
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--emulator-audio")) {
        if let Err(error) = emulator_audio::run() {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    #[cfg(unix)]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--internal-update")) {
        if let Err(error) = updater::helper() {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    #[cfg(unix)]
    if std::env::args().nth(1).as_deref() == Some("--internal-uninstall") {
        if let Err(error) = android_hub_infrastructure::run_uninstall_helper() {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    app::run()
}
