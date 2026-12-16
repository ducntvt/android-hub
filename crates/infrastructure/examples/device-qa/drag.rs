//! Exercise the authenticated display worker without a renderer or host mouse.
use super::{Backend, Duration, Input, Instant, Session, adb, ready};
use android_hub_domain::Profile;
use std::path::Path;

async fn wait_color(session: &Session, white: bool) -> Result<(), String> {
    let updates = session.updates();
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            updates.notified().await;
            let (frame, error, _) = session.take_frame();
            if let Some(error) = error {
                return Err(error);
            }
            if let Some(frame) = frame {
                if (frame.width, frame.height, frame.rotation) != (720, 1280, 0) {
                    return Err("Expected a portrait 720x1280 QA device".into());
                }
                let offset = (640 * 720 + 360) * 4;
                let color = if white { 255 } else { 0 };
                if frame.pixels[offset..offset + 3] == [color; 3] {
                    return Ok(());
                }
            }
        }
    })
    .await
    .map_err(|_| "Missing drag response in QA fixture".to_string())?
}

pub(super) async fn probe(
    backend: Backend,
    profile: Profile,
    pid: u32,
    sdk: &Path,
) -> Result<(), String> {
    let port = profile.port;
    let name = adb(sdk, port, &["emu", "avd", "name"]).await?;
    if name.lines().next() != Some(profile.id.as_str()) {
        return Err("Unexpected AVD".into());
    }
    let opened = adb(
        sdk,
        port,
        &[
            "shell",
            "am",
            "start",
            "-S",
            "-W",
            "-n",
            "local.androidhub.inputqa/.InputActivity",
            "--ez",
            "dragProbe",
            "true",
            "--ez",
            "motion",
            "true",
        ],
    )
    .await?;
    if !opened.contains("Status: ok") {
        return Err("Could not start drag probe".into());
    }
    let session = Session::open(backend, profile, pid);
    ready(&session).await?;
    let generation = session.input_generation().ok_or("No input connection")?;
    let send = |event| session.send_in_generation(event, generation);
    tokio::time::sleep(Duration::from_secs(1)).await;
    wait_color(&session, false).await?;
    let mut white = false;
    for (label, steps, interval) in [("paced", 12, 8333), ("burst", 32, 0)] {
        let focus = adb(sdk, port, &["shell", "dumpsys", "window"]).await?;
        if !focus
            .lines()
            .any(|s| s.contains("mCurrentFocus") && s.contains("local.androidhub.inputqa/"))
        {
            return Err("Input QA fixture must be focused".into());
        }
        for trial in 0..50 {
            let start = Instant::now();
            send(Input::Mouse {
                x: 120,
                y: 640,
                down: true,
            })?;
            for i in 1..=steps {
                if interval > 0 {
                    tokio::time::sleep_until(start + Duration::from_micros(interval * i as u64))
                        .await;
                }
                send(Input::Drag {
                    x: 120 + 480 * i / steps,
                    y: 640,
                })?;
            }
            let release = Instant::now();
            send(Input::Mouse {
                x: 600,
                y: 640,
                down: false,
            })?;
            white = !white;
            wait_color(&session, white).await?;
            println!("DRAG,{label},{trial},{}", release.elapsed().as_micros());
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    }
    Ok(())
}
