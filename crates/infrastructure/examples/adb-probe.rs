//! Read-only load probe for already running, disposable QA profiles.
//! No guest identifiers, boot IDs or log text are emitted.
use android_hub_infrastructure::{Backend, LogSource};
use serde_json::json;
use std::{path::PathBuf, time::Instant};
use tokio::task::JoinSet;

#[tokio::main]
async fn main() -> Result<(), String> {
    let root = std::env::var_os("ANDROID_HUB_ROOT")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && p.join("allow-radb-qa").is_file())
        .ok_or("Set ANDROID_HUB_ROOT to a marked disposable root")?;
    let rounds = std::env::args()
        .nth(1)
        .and_then(|n| n.parse::<usize>().ok())
        .filter(|n| (1..=10000).contains(n))
        .ok_or("Expected 1..10000 rounds")?;
    let backend = Backend::new(root)?;
    let state = backend.snapshot()?;
    let mut targets = Vec::new();
    for profile in state.profiles {
        if let Some(pid) = state.runtime.get(&profile.id).and_then(|r| r.pid) {
            let boot = backend.observe_boot(&profile, pid).await?;
            if !boot.completed {
                return Err("Guest not ready".into());
            }
            targets.push((profile, pid, boot.boot_id));
        }
    }
    if targets.is_empty() {
        return Err("No running QA guests".into());
    }
    let mut failures = 0;
    for round in 0..rounds {
        let before = failures;
        let mut tasks = JoinSet::new();
        for (index, (profile, pid, boot)) in targets.iter().enumerate() {
            let (backend, profile, pid, boot) =
                (backend.clone(), profile.clone(), *pid, boot.clone());
            tasks.spawn(async move {
                let start = Instant::now();
                let result = backend.observe_boot(&profile, pid).await;
                let boot_us = start.elapsed().as_micros();
                let failure = match result {
                    Ok(o) if o.boot_id != boot => Some("boot_changed"),
                    Ok(o) if !o.completed => Some("not_ready"),
                    Err(_) => Some("boot_probe"),
                    Ok(_) => None,
                };
                if failure.is_some() {
                    return (index, boot_us, None, failure);
                }
                let start = Instant::now();
                match backend
                    .device_log(&profile, Some(pid), LogSource::Logcat)
                    .await
                {
                    Ok(_) => (index, boot_us, Some(start.elapsed().as_micros()), None),
                    Err(_) => (index, boot_us, None, Some("logcat")),
                }
            });
        }
        while let Some(result) = tasks.join_next().await {
            let (slot, boot_us, logs_us, failure) = result.map_err(|_| "Probe task failed")?;
            failures += usize::from(logs_us.is_none());
            println!(
                "{}",
                json!({"round":round,"slot":slot,"boot_us":boot_us,"logs_us":logs_us,"failure":failure})
            );
        }
        // Offline responses can take just a few milliseconds. Avoid a hot
        // retry loop while keeping every failed observation in the trace.
        if failures > before && round + 1 < rounds {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        }
    }
    if failures != 0 {
        return Err(format!("{failures} incomplete probes"));
    }
    Ok(())
}
