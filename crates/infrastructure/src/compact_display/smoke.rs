//! Opt-in real-guest test; creates/stops only a disposable registered device.
use super::*;
use android_hub_domain::CreateRequest;
use std::{
    fs,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

#[tokio::test]
#[ignore = "boots one disposable Android 16 guest using the installed SDK; changes only its display/font settings"]
async fn applies_smallest_steps_to_disposable_guest() -> Result<(), String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(crate::err)?
        .as_millis();
    let root = std::env::temp_dir().join(format!("hub-compact-smoke-{stamp}"));
    fs::create_dir(&root).map_err(crate::err)?;
    println!("Disposable root: {}", root.display());
    let backend = Backend::new(root.clone())?;
    backend.initialize()?;
    let result = async {
        // A separate root cannot see the user's registry. Reserve lower ports in
        // this fixture so create_with chooses a free slot without touching theirs.
        let port = (5584u16..=5680)
            .step_by(2)
            .find(|port| [*port, *port + 1, *port + 3000].into_iter().all(|p| {
                std::net::TcpListener::bind(("127.0.0.1", p)).is_ok()
            }))
            .ok_or("No free QA emulator ports")?;
        let reserved: Vec<_> = (5584..port).step_by(2).map(|p| {
            Profile::standard(format!("hub-compact-reserved-{p}"), "Reserved port".into(), p)
        }).collect();
        backend.write_profiles(&reserved)?;
        let mut request = CreateRequest::suggested(&[]);
        request.name = "Compact display QA".into();
        request.ram_mb = 2048;
        request.fps = 15;
        let created = backend.create_with(request);
        let owned: Vec<_> = backend.read_profiles()?.into_iter()
            .filter(|p| !p.id.starts_with("hub-compact-reserved-")).collect();
        backend.write_profiles(&owned)?;
        let created = created.map_err(|e| e.message)?;
        let profile = created.profile;
        let state = backend.start(&profile.id)?;
        let pid = state.runtime.get(&profile.id).and_then(|r| r.pid).ok_or("Missing QA engine")?;
        let deadline = Instant::now() + Duration::from_secs(120);
        let observation = loop {
            if let Ok(observation) = backend.observe_boot(&profile, pid).await
                && observation.completed
            {
                break observation;
            }
            if Instant::now() >= deadline { return Err("Disposable boot timed out".to_owned()); }
            tokio::time::sleep(Duration::from_secs(2)).await;
        };
        backend.apply_compact_display(&profile, pid, &observation.boot_id).await?;
        // Independent readback, then repeat to ensure an existing override never
        // becomes the base density (272 must not shrink again to 230).
        let transport = backend.boot_transport(&profile, pid).await?;
        for _ in 0..2 {
            let value = backend.boot_adb(&["-t", &transport, "shell",
                "wm density; settings --user current get system font_scale; cat /proc/sys/kernel/random/boot_id"]).await?;
            verify(&value, &observation.boot_id, 272)?;
            println!("Verified Android 16: physical density 320, override 272, font scale 0.85");
            backend.apply_compact_display(&profile, pid, &observation.boot_id).await?;
        }
        Ok(())
    }.await;
    // Retain the root if safe shutdown cannot be proved, even on a test failure.
    backend.stop_all()?;
    for profile in backend.read_profiles()? {
        let deadline = Instant::now() + Duration::from_secs(75);
        loop {
            match backend.ensure_stopped(&profile) {
                Ok(()) => break,
                Err(error) if Instant::now() >= deadline => return Err(error),
                Err(_) => tokio::time::sleep(Duration::from_millis(500)).await,
            }
        }
    }
    fs::remove_dir_all(&root).map_err(crate::err)?;
    println!("Disposable engine stopped and root removed");
    result
}
