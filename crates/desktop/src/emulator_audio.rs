//! Opt-in audio route for one running Android Hub emulator on macOS.
#[cfg_attr(windows, path = "emulator_audio/windows_output.rs")]
mod output;

use android_hub_infrastructure::Backend;
use std::{env, path::PathBuf, time::Duration};
use tokio::{io::AsyncReadExt, time::timeout};

fn port(serial: &str) -> Option<u16> {
    let n = serial.strip_prefix("emulator-")?.parse::<u16>().ok()?;
    (format!("emulator-{n}") == serial).then_some(n)
}

fn peak(pcm: &[u8]) -> u16 {
    pcm.chunks_exact(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs())
        .max()
        .unwrap_or(0)
}

// Link both channels. Reduce gain immediately on transients and recover slowly.
fn boost(pcm: &mut [u8], gain: &mut f32) {
    let ceiling = 4096.0 / f32::from(peak(pcm).max(1));
    *gain = (*gain * 1.02).min(32.0).min(ceiling);
    for sample in pcm.chunks_exact_mut(2) {
        let value = i16::from_le_bytes([sample[0], sample[1]]);
        sample.copy_from_slice(&((f32::from(value) * *gain) as i16).to_le_bytes());
    }
}

async fn route(
    backend: Backend,
    serial: &str,
    port: u16,
    levels: bool,
    amplify: bool,
) -> Result<(), String> {
    let mut stream = backend.emulator_audio(port).await?;
    let mut output = output::Output::new()?;
    let mut pcm = [0; output::BLOCK];
    let mut blocks = 0u64;
    let mut highest = 0;
    let mut gain = 32.0;
    loop {
        timeout(Duration::from_secs(6), stream.pcm.read_exact(&mut pcm))
            .await
            .map_err(|_| "No audio data from Android")?
            .map_err(|e| format!("Audio stream ended: {e}"))?;
        if amplify {
            boost(&mut pcm, &mut gain);
        }
        output.write(&pcm).await?;
        blocks += 1;
        if blocks == 3 {
            eprintln!("{serial} → macOS. Ctrl+C to disconnect.");
        }
        if levels {
            highest = highest.max(peak(&pcm));
            if blocks.is_multiple_of(50) {
                eprintln!("{}s PCM peak: {highest}/32768", blocks / 50);
                highest = 0;
            }
        }
    }
}

#[tokio::main(flavor = "current_thread")]
pub async fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(2).collect();
    let [serial, flags @ ..] = args.as_slice() else {
        return Err(
            "Usage: android-hub --emulator-audio emulator-5588 [--levels] [--boost]".into(),
        );
    };
    let mut levels = false;
    let mut amplify = false;
    for flag in flags {
        match flag.as_str() {
            "--levels" => levels = true,
            "--boost" => amplify = true,
            _ => return Err(format!("Unknown option: {flag}")),
        }
    }
    let port = port(serial).ok_or("Expected emulator-<port>")?;
    let home = PathBuf::from(
        env::var_os(if cfg!(windows) {
            "LOCALAPPDATA"
        } else {
            "HOME"
        })
        .ok_or("Missing HOME")?,
    );
    let root = crate::data_root::resolve(env::var_os("ANDROID_HUB_ROOT").map(PathBuf::from), &home);
    let backend = Backend::new(root)?;
    tokio::select! {
        result = route(backend, serial, port, levels, amplify) => result,
        stop = tokio::signal::ctrl_c() => stop.map_err(|e| e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boost_keeps_silence_and_limits_both_channels_together() {
        let mut gain = 32.0;
        let mut pcm = [0; 4];
        boost(&mut pcm, &mut gain);
        assert_eq!(peak(&pcm), 0);
        pcm = [59, 0, 0, 0];
        boost(&mut pcm, &mut gain);
        assert_eq!(peak(&pcm), 1888);
        pcm = [0, 128, 0, 64];
        boost(&mut pcm, &mut gain);
        assert_eq!(pcm, [0, 240, 0, 8]);
    }

    #[test]
    fn measures_signed_little_endian_pcm_in_both_channels() {
        assert_eq!(peak(&[0; 4]), 0);
        assert_eq!(peak(&[1, 0, 0, 128]), 32768);
        assert_eq!(peak(&[255, 127, 255, 255]), 32767);
    }

    #[test]
    fn requires_explicit_emulator_serial() {
        assert_eq!(port("emulator-5588"), Some(5588));
        for bad in [
            "",
            "emulator-05588",
            "emulator-65536",
            "emulator-+5588",
            "usb",
            "5588",
        ] {
            assert_eq!(port(bad), None);
        }
    }
}
