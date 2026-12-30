//! NSIS owns the per-user installation. Its uninstaller never removes Hub data.
use crate::{Backend, err};
use std::{path::PathBuf, process::Command};
pub(crate) const PENDING: &str = "uninstall-pending.json";
#[derive(Clone, Debug, PartialEq)]
pub struct UninstallPlan {
    installer: PathBuf,
}
impl Backend {
    pub fn prepare_uninstall(&self) -> Result<UninstallPlan, String> {
        let app = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Missing LocalAppData")?)
            .join("Programs/Android Hub");
        let installer = app.join("Uninstall.exe");
        if !installer.is_file()
            || std::env::current_exe()
                .map_err(err)?
                .canonicalize()
                .map_err(err)?
                != app.join("AndroidHub.exe").canonicalize().map_err(err)?
        {
            return Err(
                "Portable ZIP · Close Android Hub and remove the extracted app folder.".into(),
            );
        }
        if !crate::windows_fs::symlink_metadata(&installer)
            .map_err(err)?
            .is_file()
        {
            return Err("Invalid Windows uninstaller".into());
        }
        Ok(UninstallPlan { installer })
    }
    pub fn launch_uninstall(&self, plan: UninstallPlan, _keep_backups: bool) -> Result<(), String> {
        if self.prepare_uninstall()? != plan {
            return Err("Installer changed".into());
        }
        Command::new(plan.installer)
            .spawn()
            .map(|_| ())
            .map_err(err)
    }
}
