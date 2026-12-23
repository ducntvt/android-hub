//! Stream one APK to Package Manager without a guest staging file.
use crate::{Backend, adb::Shell};
use android_hub_domain::Profile;
use std::{path::Path, time::Duration};
use tokio::{io::AsyncReadExt, sync::watch};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApkStage {
    Uploading(u8),
    Cancelled,
    Installing,
}

#[derive(Clone, Debug)]
pub struct ApkTransfer(watch::Sender<ApkStage>);

impl Default for ApkTransfer {
    fn default() -> Self {
        Self(watch::channel(ApkStage::Uploading(0)).0)
    }
}

impl ApkTransfer {
    pub fn stage(&self) -> ApkStage {
        *self.0.borrow()
    }
    pub fn cancel(&self) {
        self.advance(ApkStage::Cancelled);
    }
    // Cancellation and the final write must be mutually exclusive.
    pub(super) fn advance(&self, next: ApkStage) -> bool {
        self.0.send_if_modified(|current| {
            if !matches!(current, ApkStage::Uploading(_)) {
                return false;
            }
            *current = next;
            true
        })
    }

    pub(super) async fn install(
        &self,
        backend: &Backend,
        profile: &Profile,
        pid: u32,
        path: &Path,
        expected: u64,
    ) -> Result<(), String> {
        let mut cancelled = self.0.subscribe();
        let upload = async {
            let mut file = tokio::fs::File::open(path).await.map_err(crate::err)?;
            let size = file.metadata().await.map_err(crate::err)?.len();
            if size == 0 || size != expected {
                return Err("APK đã thay đổi; hãy chọn lại".into());
            }
            let transport = backend.boot_transport(profile, pid).await?;
            let ready = backend
                .boot_shell(
                    &transport,
                    "cat /proc/sys/kernel/random/boot_id; getprop sys.boot_completed",
                )
                .await?;
            let mut lines = ready.lines();
            let boot = crate::scroll::boot_identity(lines.next().unwrap_or_default())?;
            if lines.next() != Some("1") {
                return Err("Android chưa boot xong; hãy thử lại sau".into());
            }
            backend.probe_engine(profile, pid).await?;
            // Only validated boot IDs and a numeric size enter the script.
            // -R preserves the existing refusal to replace installed packages.
            let script = format!(
                "[ \"$(cat /proc/sys/kernel/random/boot_id)\" = '{boot}' ] && exec cmd package install -R -S {size}"
            );
            let mut shell = Shell::open(backend, &transport, &script).await?;
            self.send(&mut shell, &mut file, size).await?;
            backend.probe_engine(profile, pid).await?;
            Ok(())
        };
        tokio::select! {
            biased;
            _=cancelled.wait_for(|s| *s==ApkStage::Cancelled)=>Err("Đã hủy".into()),
            result=tokio::time::timeout(Duration::from_secs(180),upload)=>result.map_err(|_|"Cài APK quá thời gian; kiểm tra ứng dụng trong Android")?,
        }
    }

    async fn send(
        &self,
        shell: &mut Shell,
        file: &mut (impl tokio::io::AsyncRead + Unpin),
        size: u64,
    ) -> Result<(), String> {
        let mut buffer = vec![0; 64 * 1024];
        let mut sent = 0;
        while sent < size {
            let n = (size - sent).min(buffer.len() as u64) as usize;
            file.read_exact(&mut buffer[..n])
                .await
                .map_err(|_| "Không đọc được APK")?;
            if sent + n as u64 == size && !self.advance(ApkStage::Installing) {
                return Err("Đã hủy".into());
            }
            shell
                .write(&buffer[..n])
                .await
                .map_err(|_| "Không gửi được APK")?;
            sent += n as u64;
            if sent < size
                && !self.advance(ApkStage::Uploading((sent.saturating_mul(100) / size) as u8))
            {
                return Err("Đã hủy".into());
            }
        }
        let output = shell
            .collect(8192)
            .await
            .map_err(|_| "Chưa xác nhận cài APK thành công")?;
        if output.trim() != "Success" {
            return Err("Chưa xác nhận cài APK thành công".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancel_and_install_are_exclusive() {
        let transfer = ApkTransfer::default();
        transfer.cancel();
        assert!(!transfer.advance(ApkStage::Installing));
        assert_eq!(transfer.stage(), ApkStage::Cancelled);
        let transfer = ApkTransfer::default();
        assert!(transfer.advance(ApkStage::Installing));
        transfer.cancel();
        assert_eq!(transfer.stage(), ApkStage::Installing);
    }

    fn fixture(script: &str) -> Shell {
        let mut cmd = tokio::process::Command::new("/bin/sh");
        cmd.args(["-c", script]);
        Shell::spawn(cmd).unwrap()
    }

    #[tokio::test]
    async fn installer_needs_exact_size_and_explicit_success() {
        for (bytes, reply, ok) in [
            (4, "Success", true),
            (4, "Failure", false),
            (4, "", false),
            (3, "Success", false),
        ] {
            let mut shell = fixture(&format!(
                "dd bs=1 count=4 of=/dev/null 2>/dev/null; echo '{reply}'"
            ));
            let transfer = ApkTransfer::default();
            let mut data = &b"test"[..bytes];
            let result = tokio::time::timeout(
                Duration::from_secs(2),
                transfer.send(&mut shell, &mut data, 4),
            )
            .await
            .unwrap();
            assert_eq!(result.is_ok(), ok);
        }
    }

    #[tokio::test]
    async fn cancel_before_final_chunk_prevents_install() {
        use tokio::io::AsyncWriteExt;
        let mut shell = fixture("exec cat >/dev/null");
        let transfer = ApkTransfer::default();
        let mut updates = transfer.0.subscribe();
        let (mut writer, mut reader) = tokio::io::duplex(65536);
        let feed = async {
            writer.write_all(&vec![0; 65536]).await.unwrap();
            updates.changed().await.unwrap();
            assert_eq!(transfer.stage(), ApkStage::Uploading(50));
            transfer.cancel();
            writer.write_all(&vec![0; 65536]).await.unwrap();
        };
        let result = tokio::time::timeout(Duration::from_secs(3), async {
            tokio::join!(feed, transfer.send(&mut shell, &mut reader, 131072)).1
        })
        .await
        .unwrap();
        assert!(result.is_err());
        assert_eq!(transfer.stage(), ApkStage::Cancelled);
    }
}
