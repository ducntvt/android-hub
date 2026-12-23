//! One read-only Android sample, with both CPU readings in the same shell.
use crate::{Backend, scroll::boot_identity};

#[derive(Clone, Debug, PartialEq)]
pub struct AndroidUsage {
    pub cpu_percent: Option<f64>,
    pub memory_mib: Option<(u64, u64)>,
}

impl Backend {
    pub async fn android_usage(&self, port: u16, boot: &str) -> Option<AndroidUsage> {
        let serial = format!("emulator-{port}");
        let transport = self.boot_device(&serial).await.ok()?;
        let output = self.boot_shell(&transport,
            "cat /proc/sys/kernel/random/boot_id; head -n 1 /proc/stat; sleep 0.5; head -n 1 /proc/stat; cat /proc/meminfo; cat /proc/sys/kernel/random/boot_id"
        ).await.ok()?;
        parse(&output, boot)
    }
}

fn parse(output: &str, boot: &str) -> Option<AndroidUsage> {
    let mut lines = output.lines();
    if boot_identity(lines.next()?).ok()? != boot || boot_identity(lines.next_back()?).ok()? != boot
    {
        return None;
    }
    let mut samples = lines.clone().filter(|line| line.starts_with("cpu "));
    let cpu_percent = samples
        .next()
        .zip(samples.next())
        .and_then(|(a, b)| cpu_delta(a, b));
    let kib = |key: &str| {
        let mut fields = lines
            .clone()
            .find_map(|line| line.strip_prefix(key))?
            .split_whitespace();
        let value = fields.next()?.parse::<u64>().ok()?;
        (fields.next()? == "kB").then_some(value)
    };
    let memory_mib = kib("MemTotal:")
        .zip(kib("MemAvailable:"))
        .and_then(|(total, available)| {
            let used = total.checked_sub(available)?;
            (total >= 1024).then_some((used / 1024, total / 1024))
        });
    Some(AndroidUsage {
        cpu_percent,
        memory_mib,
    })
}

fn cpu_delta(before: &str, after: &str) -> Option<f64> {
    // Aggregate across vCPUs. Guest ticks are already counted in user/nice.
    let mut a = before.split_whitespace().skip(1);
    let mut b = after.split_whitespace().skip(1);
    let mut total = 0u64;
    let mut busy = 0u64;
    for index in 0..8 {
        let delta = b
            .next()?
            .parse::<u64>()
            .ok()?
            .checked_sub(a.next()?.parse().ok()?)?;
        total = total.checked_add(delta)?;
        if !matches!(index, 3 | 4) {
            // idle, iowait
            busy += delta;
        }
    }
    (total > 0).then(|| 100. * busy as f64 / total as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    const BOOT: &str = "12345678-1234-1234-1234-123456789abc";

    #[test]
    fn measures_guest_capacity_and_available_memory() {
        let output = format!(
            "{BOOT}\ncpu  7008 1406 15751 1104536 638 18668 991 0 0 0\ncpu  7009 1406 15755 1104741 638 18671 991 0 0 0\nMemTotal: 3046940 kB\nMemFree: 409004 kB\nMemAvailable: 1640336 kB\n{BOOT}\n"
        );
        let usage = parse(&output, BOOT).unwrap();
        assert_eq!(usage.memory_mib, Some((1373, 2975)));
        assert_eq!(usage.cpu_percent, Some(800. / 213.));
        assert!(parse(&output, "other").is_none());
        assert!(
            parse(&output.replace("MemAvailable:", "Missing:"), BOOT)
                .unwrap()
                .memory_mib
                .is_none()
        );
    }

    #[test]
    fn rejects_reset_or_stalled_counters_and_ignores_guest_ticks() {
        let a = "cpu 1 0 0 0 0 0 0 0 0 0";
        let b = "cpu 2 0 0 2 1 0 0 0 1 0";
        assert_eq!(cpu_delta(a, b), Some(25.));
        assert_eq!(cpu_delta(b, a), None);
        assert_eq!(cpu_delta(a, a), None);
        assert_eq!(cpu_delta(a, "cpu 1"), None);
    }
}
