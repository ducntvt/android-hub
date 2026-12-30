//! One pinned, duplex shell. Dropping it closes the socket or kills the SDK child.
use super::{FAILED, client};
use crate::Backend;
use radb::{ShellV2Event, ShellV2Session};
use std::process::Stdio;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    process::{Child, Command},
};

pub(crate) enum Shell {
    Native(ShellV2Session),
    Cli(Box<Child>),
}

impl Shell {
    pub(crate) fn spawn(mut command: Command) -> Result<Self, String> {
        #[cfg(windows)]
        command.creation_flags(0x08000000);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map(Box::new)
            .map(Self::Cli)
            .map_err(|_| FAILED.into())
    }
    pub(crate) async fn open(
        backend: &Backend,
        transport: &str,
        script: &str,
    ) -> Result<Self, String> {
        if let Some(client) = client() {
            let id = transport.parse().map_err(|_| FAILED)?;
            return client
                .device_by_transport_id(id)
                .shell_v2_session(script)
                .await
                .map(Self::Native)
                .map_err(|_| FAILED.into());
        }
        let mut cmd = Command::new(backend.sdk.join(crate::ADB));
        cmd.args(["-t", transport, "shell", "-T", script]);
        Self::spawn(cmd)
    }
    pub(crate) async fn write(&mut self, data: &[u8]) -> Result<(), String> {
        match self {
            Self::Native(session) => session.write_stdin(data).await.map_err(|_| FAILED.into()),
            Self::Cli(child) => {
                let stdin = child.stdin.as_mut().ok_or(FAILED)?;
                stdin.write_all(data).await.map_err(|_| FAILED)?;
                stdin.flush().await.map_err(|_| FAILED.into())
            }
        }
    }
    pub(crate) async fn next(&mut self) -> Result<Option<Vec<u8>>, String> {
        match self {
            Self::Native(session) => loop {
                match session.next_event().await.map_err(|_| FAILED)? {
                    Some(ShellV2Event::Stdout(bytes)) => return Ok(Some(bytes)),
                    Some(ShellV2Event::Stderr(_)) => (),
                    Some(ShellV2Event::Exit(0)) => return Ok(None),
                    _ => return Err(FAILED.into()),
                }
            },
            Self::Cli(child) => {
                let mut buf = vec![0; 8192];
                let n = child
                    .stdout
                    .as_mut()
                    .ok_or(FAILED)?
                    .read(&mut buf)
                    .await
                    .map_err(|_| FAILED)?;
                if n > 0 {
                    buf.truncate(n);
                    return Ok(Some(buf));
                }
                if child.wait().await.map_err(|_| FAILED)?.success() {
                    Ok(None)
                } else {
                    Err(FAILED.into())
                }
            }
        }
    }
    pub(crate) async fn collect(&mut self, max: usize) -> Result<String, String> {
        let mut output = Vec::new();
        while let Some(bytes) = self.next().await? {
            if output.len() + bytes.len() > max {
                return Err(FAILED.into());
            }
            output.extend(bytes);
        }
        String::from_utf8(output).map_err(|_| FAILED.into())
    }
}
