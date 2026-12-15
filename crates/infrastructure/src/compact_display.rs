//! Apply Android Settings' smallest display/font steps only after an explicit Start.
use crate::{Backend, scroll::boot_identity};
use android_hub_domain::Profile;
use std::time::Duration;

const INVALID_DENSITY: &str = "Không đọc được mật độ màn hình Android";
const NOT_CONFIRMED: &str = "Chưa xác nhận cỡ hiển thị Android";

#[cfg(test)]
mod smoke;

fn density(value: &str, prefix: &str) -> Result<u32, String> {
    let mut values = value.lines().filter_map(|line| line.strip_prefix(prefix));
    let result = values
        .next()
        .and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|v| (72..=2000).contains(v))
        .ok_or(INVALID_DENSITY)?;
    if values.next().is_some() {
        return Err(INVALID_DENSITY.into());
    }
    Ok(result)
}

fn smallest_density(physical: u32) -> u32 {
    // AOSP DisplayDensityUtils: 85% of the physical density, rounded down to even.
    ((physical as f32 * 0.85) as u32) & !1
}

// Read both values in one transport-pinned shell. The last two lines match
// verify's readback format. Reject a user switch or a reboot during the read.
const READ_DISPLAY: &str = r#"user=$(am get-current-user) || exit 1
case "$user" in ''|*[!0-9]*) exit 1 ;; esac
echo "$user"
wm density || exit 1
settings --user "$user" get system font_scale || exit 1
[ "$(am get-current-user)" = "$user" ] && [ "$(getprop sys.boot_completed)" = 1 ] || exit 1
cat /proc/sys/kernel/random/boot_id"#;

fn display_changes(value: &str, boot: &str) -> Result<Option<(u32, String)>, String> {
    let boot = boot_identity(boot)?;
    let user = value
        .lines()
        .next()
        .and_then(|v| v.parse::<u32>().ok())
        .ok_or(NOT_CONFIRMED)?;
    let target = smallest_density(density(value, "Physical density: ")?);
    let mut lines = value.trim().lines().rev();
    if lines.next() != Some(boot) {
        return Err(NOT_CONFIRMED.into());
    }
    let font = match lines.next() {
        Some("null") => None, // Android has no explicit font scale yet.
        Some(v) => Some(v.parse::<f32>().map_err(|_| NOT_CONFIRMED)?),
        None => return Err(NOT_CONFIRMED.into()),
    };
    let has_override = value.lines().any(|s| s.starts_with("Override density: "));
    let mut writes = String::new();
    if !has_override || density(value, "Override density: ")? != target {
        writes.push_str(&format!("guard && wm density {target} || exit 1\n"));
    }
    if font != Some(0.85) {
        writes.push_str(&format!(
            "guard && settings --user {user} put system font_scale 0.85 || exit 1\n"
        ));
    }
    if writes.is_empty() {
        return Ok(None);
    }
    let script = format!(
        r#"guard() {{ [ "$(cat /proc/sys/kernel/random/boot_id)" = '{boot}' ] && [ "$(getprop sys.boot_completed)" = 1 ] && [ "$(am get-current-user)" = '{user}' ]; }}
{writes}guard || exit 1
wm density || exit 1
settings --user {user} get system font_scale || exit 1
cat /proc/sys/kernel/random/boot_id"#
    );
    Ok(Some((target, script)))
}

fn verify(value: &str, boot: &str, target: u32) -> Result<(), String> {
    let mut lines = value.trim().lines().rev();
    if lines.next() != Some(boot)
        || lines.next().and_then(|v| v.parse::<f32>().ok()) != Some(0.85)
        || density(value, "Override density: ")? != target
    {
        return Err(NOT_CONFIRMED.into());
    }
    Ok(())
}

impl Backend {
    /// Bounded and cancellable. Revalidate engine/AVD/transport and guard every
    /// write with the expected boot ID; a reused serial is never a write target.
    pub async fn apply_compact_display(
        &self,
        profile: &Profile,
        pid: u32,
        boot: &str,
    ) -> Result<(), String> {
        tokio::time::timeout(Duration::from_secs(20), async {
            let boot = boot_identity(boot)?;
            let transport = self.boot_transport(profile, pid).await?;
            let shell = |script: &str| {
                let mut command = tokio::process::Command::new(self.sdk.join("platform-tools/adb"));
                command.args(["-t", &transport, "shell", script]);
                crate::lifecycle::output_bounded(command, Duration::from_secs(10))
            };
            let value = shell(READ_DISPLAY).await?;
            self.probe_engine(profile, pid).await?;
            let Some((target, script)) = display_changes(&value, boot)? else {
                return Ok(());
            };
            let result = shell(&script).await?;
            verify(&result, boot, target)?;
            self.probe_engine(profile, pid).await
        })
        .await
        .map_err(|_| NOT_CONFIRMED.to_owned())?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BOOT: &str = "12345678-1234-1234-1234-123456789abc";

    #[test]
    fn smallest_step_uses_physical_density_not_an_existing_override() {
        let value = "Physical density: 320\nOverride density: 400\n";
        assert_eq!(
            smallest_density(density(value, "Physical density: ").unwrap()),
            272
        );
        assert_eq!(smallest_density(420), 356);
        assert_eq!(smallest_density(160), 136);
        assert_eq!(
            2560 * smallest_density(160),
            1280 * smallest_density(320),
            "HiDPI keeps the original tablet's logical width after compact Start"
        );
        assert_eq!(1600 * smallest_density(160), 800 * smallest_density(320));
        assert!(density("Override density: 320", "Physical density: ").is_err());
        assert!(density("Physical density: 0", "Physical density: ").is_err());
        assert!(
            density(
                "Physical density: 320\nPhysical density: 480",
                "Physical density: "
            )
            .is_err()
        );
    }

    #[test]
    fn success_requires_both_settings_and_the_same_boot() {
        let value = format!("Physical density: 320\nOverride density: 272\n0.85\n{BOOT}\n");
        assert!(verify(&value, BOOT, 272).is_ok());
        assert!(verify(&value.replace("0.85", "1.0"), BOOT, 272).is_err());
        assert!(verify(&value.replace("272", "320"), BOOT, 272).is_err());
        assert!(verify(&value, "other boot", 272).is_err());
        assert!(display_changes(&value, "'; reboot; '").is_err());
    }

    #[test]
    fn matching_display_skips_writes_and_partial_changes_are_independent() {
        let current = format!("10\nPhysical density: 320\nOverride density: 272\n0.85\n{BOOT}\n");
        assert_eq!(display_changes(&current, BOOT).unwrap(), None);
        let (_, font) = display_changes(&current.replace("0.85", "null"), BOOT)
            .unwrap()
            .unwrap();
        assert!(font.contains("settings --user 10 put system font_scale 0.85"));
        assert!(!font.contains("wm density 272"));
        let (_, dpi) = display_changes(&current.replace("272", "400"), BOOT)
            .unwrap()
            .unwrap();
        assert!(dpi.contains("wm density 272"));
        assert!(!dpi.contains("put system font_scale"));
        for invalid in [
            current.replace(BOOT, "another-boot"),
            current.replace("0.85", "invalid"),
            current.replace("272", "invalid"),
            current.replace("10\n", "10; exit\n"),
        ] {
            assert!(display_changes(&invalid, BOOT).is_err());
        }
    }

    #[test]
    fn guest_script_refuses_writes_before_boot_or_after_session_replacement() {
        // Execute the actual shell program with guest commands replaced by fixtures.
        let stubs = r#"
cat() { printf '%s\n' "$FIXTURE_BOOT"; }
getprop() { printf '%s\n' "$FIXTURE_READY"; }
am() { printf '%s\n' "$FIXTURE_USER"; }
wm() { if [ "$#" = 2 ]; then printf 'DENSITY_WRITE\n' >&2; else printf 'Physical density: 320\nOverride density: 272\n'; fi; }
settings() { if [ "$3" = put ]; then printf 'FONT_WRITE\n' >&2; else printf '0.85\n'; fi; }
"#;
        let value = format!("0\nPhysical density: 320\n1.0\n{BOOT}\n");
        let (_, changes) = display_changes(&value, BOOT).unwrap().unwrap();
        let script = format!("{stubs}\n{changes}");
        for (boot, ready, user, allowed) in [
            (BOOT, "1", "0", true),
            (BOOT, "0", "0", false),
            ("other", "1", "0", false),
            (BOOT, "1", "10", false),
        ] {
            let output = std::process::Command::new("/bin/sh")
                .args(["-c", &script])
                .env("FIXTURE_BOOT", boot)
                .env("FIXTURE_READY", ready)
                .env("FIXTURE_USER", user)
                .output()
                .unwrap();
            assert_eq!(output.status.success(), allowed);
            if allowed {
                assert_eq!(
                    String::from_utf8_lossy(&output.stderr),
                    "DENSITY_WRITE\nFONT_WRITE\n"
                );
                verify(&String::from_utf8_lossy(&output.stdout), BOOT, 272).unwrap();
            } else {
                assert!(
                    output.stderr.is_empty(),
                    "settings were written to an unready or replaced guest"
                );
            }
        }
    }
}
