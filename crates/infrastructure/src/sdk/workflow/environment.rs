//! First-run planning is offline. Only an explicitly approved plan can install or switch tools.
use super::{BTreeSet, Backend, Ordering, SdkPlan, SdkSetupControl, err};
#[cfg(windows)]
use crate::windows_fs::PrivateMode;
use crate::{
    SdkLicense,
    sdk::{install::private_directory, setup::usable},
};
use sha2::{Digest, Sha256};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const JRE: &str = "jdk-21.0.13.1+2-jre";
#[cfg(windows)]
const JAVA_URL: &str = "https://github.com/adoptium/temurin21-binaries/releases/download/jdk-21.0.13.1%2B2/OpenJDK21U-jre_x64_windows_hotspot_21.0.13.1_2.zip";
#[cfg(windows)]
const JAVA_BYTES: u64 = 49_108_427;
#[cfg(windows)]
const JAVA_SHA: &str = "e15ee1e54a5a3b38027a09cedfa87bc3348d7dd3ce50866dd3d9671d7fffc6c1";
#[cfg(unix)]
const JAVA_URL: &str = "https://github.com/adoptium/temurin21-binaries/releases/download/jdk-21.0.13.1%2B2/OpenJDK21U-jre_aarch64_mac_hotspot_21.0.13.1_2.tar.gz";
#[cfg(unix)]
const JAVA_BYTES: u64 = 47_946_379;
#[cfg(unix)]
const JAVA_SHA: &str = "848feb1906c7de79de4f8391636042193fbd46eff86e26299506c4656f62c260";
const LICENSE: &str = include_str!("../../../resources/temurin-21-LICENSE.txt");

#[derive(Debug, Clone)]
pub struct EnvironmentPlan {
    sdk: Option<PathBuf>,
    java: Option<PathBuf>,
    tools: Option<SdkPlan>,
    licenses: Vec<SdkLicense>,
}
impl EnvironmentPlan {
    fn new(sdk: Option<PathBuf>, java: Option<PathBuf>) -> Result<Self, String> {
        let tools = if sdk.is_none() {
            Some(SdkPlan::common_tools()?)
        } else {
            None
        };
        let mut licenses = tools
            .as_ref()
            .map(|p| p.licenses().to_vec())
            .unwrap_or_default();
        if java.is_none() {
            licenses.push(SdkLicense {
                id: "Eclipse Temurin 21 · GPLv2 + Classpath Exception".into(),
                text: LICENSE.into(),
                sha256: hex(Sha256::digest(LICENSE).as_slice()),
            });
        }
        Ok(Self {
            sdk,
            java,
            tools,
            licenses,
        })
    }
    pub fn licenses(&self) -> &[SdkLicense] {
        &self.licenses
    }
    pub fn needs_java(&self) -> bool {
        self.java.is_none()
    }
    pub fn needs_sdk(&self) -> bool {
        self.tools.is_some()
    }
    pub fn download_bytes(&self) -> u64 {
        self.tools.as_ref().map_or(0, SdkPlan::download_bytes)
            + if self.needs_java() { JAVA_BYTES } else { 0 }
    }
    pub fn approved(&self, accepted: &BTreeSet<String>) -> bool {
        self.licenses.len() == accepted.len()
            && self.licenses.iter().all(|l| accepted.contains(&l.sha256))
    }
}

fn sdk_present(path: &Path) -> bool {
    path.is_absolute()
        && (if cfg!(windows) {
            [
                "platform-tools/adb.exe",
                "emulator/emulator.exe",
                "cmdline-tools/latest/bin/avdmanager.bat",
            ]
        } else {
            [
                "platform-tools/adb",
                "emulator/emulator",
                "cmdline-tools/latest/bin/avdmanager",
            ]
        })
        .iter()
        .all(|rel| usable(&path.join(rel), true))
        && usable(&path.join("emulator/lib/hardware-properties.ini"), false)
        && usable(
            &path.join("cmdline-tools/latest/lib/avdmanager-classpath.jar"),
            false,
        )
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn verify_java(path: &Path) -> Result<(), String> {
    if crate::sdk::download::file_size(path)? != Some(JAVA_BYTES) {
        return Err("Java download size mismatch".into());
    }
    let mut digest = Sha256::new();
    use std::io::Read;
    let mut file = fs::File::open(path).map_err(err)?;
    let mut buffer = [0; 65536];
    loop {
        let n = file.read(&mut buffer).map_err(err)?;
        if n == 0 {
            break;
        }
        digest.update(&buffer[..n]);
    }
    if hex(&digest.finalize()) != JAVA_SHA {
        return Err("Java SHA-256 mismatch".into());
    }
    Ok(())
}

impl Backend {
    fn managed_java(&self) -> PathBuf {
        self.runtime()
            .join("managed-java")
            .join(JRE)
            .join(if cfg!(windows) { "" } else { "Contents/Home" })
    }

    pub fn environment_ready(&self) -> bool {
        sdk_present(&self.sdk)
            && self.ensure_creation_tools().is_ok()
            && self
                .java_home()
                .and_then(|home| self.probe_java_home(&home))
                .is_ok()
    }

    pub fn environment_plan(&self) -> Result<EnvironmentPlan, String> {
        let mut sdk = sdk_present(&self.sdk).then(|| self.sdk.clone());
        let mut candidates = vec![self.java_home()?, self.managed_java()];
        if sdk.is_none() {
            if std::env::var_os("ANDROID_SDK_ROOT").is_some() {
                return Err("ANDROID_SDK_ROOT đang trỏ tới SDK thiếu công cụ.".into());
            }
            // Never silently redirect existing devices to a different SDK.
            self.ensure_no_avd_data()?;
            if let Some(entry) = self
                .managed_sdk_catalog()?
                .sdks
                .into_iter()
                .find(|e| sdk_present(&e.path))
            {
                sdk = Some(entry.path);
            } else {
                sdk = std::env::var_os("ANDROID_HOME")
                    .map(PathBuf::from)
                    .filter(|p| sdk_present(p));
            }
        }
        if let Some(path) = std::env::var_os("JAVA_HOME") {
            candidates.push(path.into())
        }
        #[cfg(unix)]
        if let Ok(output) = Command::new("/usr/libexec/java_home")
            .args(["-F", "-v", "17+", "-a", "arm64"])
            .output()
            && output.status.success()
        {
            candidates.push(String::from_utf8_lossy(&output.stdout).trim().into());
        }
        #[cfg(unix)]
        for name in ["openjdk@21", "openjdk", "openjdk@17"] {
            candidates
                .push(format!("/opt/homebrew/opt/{name}/libexec/openjdk.jdk/Contents/Home").into());
        }
        if Self::java_override().is_some() {
            candidates.truncate(1);
        }
        let java = candidates
            .into_iter()
            .filter(|p| {
                p.is_absolute()
                    && usable(
                        &p.join(if cfg!(windows) {
                            "bin/java.exe"
                        } else {
                            "bin/java"
                        }),
                        true,
                    )
            })
            .find_map(|p| self.probe_java_home(&p).ok());
        if Self::java_override().is_some() && java.is_none() {
            return Err(if cfg!(windows) {
                "ANDROID_HUB_JAVA_HOME cần Java 17+ x64."
            } else {
                "ANDROID_HUB_JAVA_HOME cần Java 17+ ARM64."
            }
            .into());
        }
        EnvironmentPlan::new(sdk, java)
    }

    fn install_java(&self, control: &SdkSetupControl) -> Result<PathBuf, String> {
        let root = self.runtime().join("managed-java");
        private_directory(&root)?;
        let mut options = fs::OpenOptions::new();
        #[cfg(unix)]
        options.custom_flags(libc::O_NOFOLLOW);
        let lock = options
            .create(true)
            .truncate(false)
            .write(true)
            .mode(0o600)
            .open(root.join("install.lock"))
            .map_err(err)?;
        let guard = crate::file_lock::FileLock::acquire(lock, "Java installation in progress")?;
        let dest = root.join(JRE);
        if dest.try_exists().map_err(err)? {
            return self.probe_java_home(&self.managed_java());
        }
        let tmp = root.join(format!(
            ".stage-{}-{}",
            std::process::id(),
            crate::SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&tmp)
            .map_err(err)?;
        let result = (|| {
            control.check()?;
            control.stage.store(15, Ordering::Release);
            let file = tmp.join(if cfg!(windows) {
                "java.zip"
            } else {
                "java.tar.gz"
            });
            let mut cmd = crate::curl()?;
            cmd.args([
                "--disable",
                "--fail",
                "--silent",
                "--show-error",
                "--location",
                "--max-redirs",
                "4",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--connect-timeout",
                "20",
                "--max-time",
                "600",
                "--max-filesize",
                &JAVA_BYTES.to_string(),
                "--output",
            ])
            .arg(&file)
            .arg(JAVA_URL);
            self.run_sdk_transfer(cmd, &file, &control.java, &guard)?;
            control.check()?;
            control.stage.store(1, Ordering::Release);
            self.unpack_java(&file, &tmp, &dest, control)
        })();
        let _ = fs::remove_dir_all(&tmp);
        result
    }

    fn unpack_java(
        &self,
        file: &Path,
        tmp: &Path,
        dest: &Path,
        control: &SdkSetupControl,
    ) -> Result<PathBuf, String> {
        verify_java(file)?;
        #[cfg(unix)]
        let mut tar = Command::new("/usr/bin/tar");
        #[cfg(windows)]
        let mut tar = Command::new(crate::system_tool("tar.exe")?);
        #[cfg(unix)]
        tar.env_clear();
        tar.args(["-xf"]).arg(file).arg("-C").arg(tmp);
        self.command(tar, 120)?;
        control.check()?;
        self.probe_java_home(&tmp.join(JRE).join(if cfg!(windows) {
            ""
        } else {
            "Contents/Home"
        }))?;
        control.check()?;
        fs::rename(tmp.join(JRE), dest).map_err(err)?;
        Ok(self.managed_java())
    }

    pub fn install_environment(
        &self,
        plan: &EnvironmentPlan,
        accepted: &BTreeSet<String>,
        control: &SdkSetupControl,
    ) -> Result<(PathBuf, PathBuf), String> {
        let result = self.apply_environment(plan, accepted, control);
        control.stage.store(
            if result.is_ok() {
                12
            } else if control.canceled.load(Ordering::Acquire) {
                14
            } else {
                13
            },
            Ordering::Release,
        );
        result
    }

    fn apply_environment(
        &self,
        plan: &EnvironmentPlan,
        accepted: &BTreeSet<String>,
        control: &SdkSetupControl,
    ) -> Result<(PathBuf, PathBuf), String> {
        if !plan.approved(accepted) {
            return Err("Cần chấp nhận các điều khoản trước khi tải.".into());
        }
        control.check()?;
        if plan.needs_java()
            && fs2::available_space(self.runtime()).map_err(err)? < 512 * 1024 * 1024
        {
            return Err("Cần ít nhất 512 MiB trống để cài Java.".into());
        }
        let java = match &plan.java {
            Some(path) => path.clone(),
            None => self.install_java(control)?,
        };
        control.check()?;
        let sdk = if let Some(tools) = &plan.tools {
            let consent = tools.licenses().iter().map(|l| l.sha256.clone()).collect();
            self.prepare_sdk(tools, &consent, &java, control)?.path
        } else {
            plan.sdk.clone().ok_or("Missing SDK")?
        };
        control.check()?;
        control.stage.store(1, Ordering::Release);
        if sdk == self.sdk && Self::java_override().is_none() {
            return self
                .configure_java_controlled(&java, Some(control))
                .map(|j| (sdk, j));
        }
        if Self::java_override().is_some() {
            let candidate = Self {
                root: self.root.clone(),
                sdk: sdk.clone(),
            };
            candidate.probe_sdk_tools(&java)?;
            control.check()?;
            if sdk == self.sdk {
                return Ok((sdk, java));
            }
            return self.configure_sdk(&sdk).map(|p| (p, java));
        }
        self.configure_tools_controlled(&sdk, &java, Some(control))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Backend {
        let root = std::env::temp_dir().join(format!(
            "wizard-{}-{}",
            std::process::id(),
            crate::SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Backend {
            sdk: root.join("sdk"),
            root,
        }
    }

    #[test]
    fn only_missing_components_need_consent_or_downloads() {
        for sdk in [true, false] {
            for java in [true, false] {
                let plan =
                    EnvironmentPlan::new(sdk.then(|| "/sdk".into()), java.then(|| "/java".into()))
                        .unwrap();
                assert_eq!(plan.needs_sdk(), !sdk);
                assert_eq!(plan.needs_java(), !java);
                assert_eq!(
                    plan.download_bytes(),
                    if sdk {
                        0
                    } else {
                        SdkPlan::common_tools().unwrap().download_bytes()
                    } + if java { 0 } else { JAVA_BYTES }
                );
                assert_eq!(plan.approved(&BTreeSet::new()), sdk && java);
                assert_eq!(plan.licenses().iter().any(|l| l.text == LICENSE), !java);
            }
        }
    }

    #[test]
    fn incomplete_extra_or_canceled_consent_never_starts_a_transfer() {
        let b = fixture();
        let plan = EnvironmentPlan::new(None, None).unwrap();
        let mut accepted: BTreeSet<_> = plan.licenses().iter().map(|l| l.sha256.clone()).collect();
        let control = SdkSetupControl::default();
        accepted.insert("unrelated".into());
        assert!(b.install_environment(&plan, &accepted, &control).is_err());
        accepted.remove("unrelated");
        let hash = accepted.pop_first().unwrap();
        assert!(b.install_environment(&plan, &accepted, &control).is_err());
        accepted.insert(hash);
        assert!(plan.approved(&accepted));
        control.cancel();
        assert!(b.install_environment(&plan, &accepted, &control).is_err());
        assert_eq!(control.stage(), super::super::SdkSetupStage::Canceled);
        assert_eq!(fs::read_dir(&b.root).unwrap().count(), 0);
        fs::remove_dir(b.root).unwrap();
    }

    #[test]
    fn corrupt_java_is_rejected_before_extraction() {
        let b = fixture();
        let archive = b.root.join("java.tar.gz");
        let file = fs::File::create(&archive).unwrap();
        assert!(verify_java(&archive).unwrap_err().contains("size"));
        file.set_len(JAVA_BYTES).unwrap();
        assert!(verify_java(&archive).unwrap_err().contains("SHA-256"));
        fs::remove_dir_all(b.root).unwrap();
    }

    #[test]
    #[ignore = "Requires an installed SDK and HUB_TEST_JAVA_ARCHIVE"]
    fn wizard_reuses_real_sdk_and_verifies_java() {
        let mut b = fixture();
        b.sdk = Backend::environment_sdk(b.root.clone()).unwrap().sdk;
        b.initialize().unwrap();
        let archive = PathBuf::from(std::env::var_os("HUB_TEST_JAVA_ARCHIVE").unwrap());
        let root = b.runtime().join("managed-java");
        let stage = root.join(".staging");
        fs::create_dir_all(&stage).unwrap();
        let java = b
            .unpack_java(
                &archive,
                &stage,
                &root.join(JRE),
                &SdkSetupControl::default(),
            )
            .unwrap()
            .canonicalize()
            .unwrap();
        let plan = EnvironmentPlan::new(Some(b.sdk.clone()), Some(java.clone())).unwrap();
        let result = b
            .install_environment(&plan, &BTreeSet::new(), &SdkSetupControl::default())
            .unwrap();
        let reopened = Backend::new(b.root.clone()).unwrap();
        assert_eq!(
            result,
            (reopened.sdk.clone(), reopened.java_home().unwrap())
        );
        assert_eq!(java, reopened.java_home().unwrap());
        assert!(reopened.environment_ready());
        assert_eq!(reopened.environment_plan().unwrap().download_bytes(), 0);
        fs::remove_dir_all(b.root).unwrap();
    }
}
