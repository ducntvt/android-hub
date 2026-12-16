use super::*;
use android_hub_infrastructure::AndroidUsage;
use iced::{Subscription, futures::stream};
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Target {
    id: String,
    port: u16,
    pid: u32,
    boot: String,
}

#[derive(Clone, Debug)]
pub(crate) struct Reading {
    target: Target,
    at: Instant,
    usage: Option<AndroidUsage>,
}

impl Hub {
    fn resource_target(&self) -> Option<Target> {
        if !self.settings_diagnostics_open
            || self.minimized
            || self.workspace_focus
            || self.history_open
            || self.preferences_open
            || self.sdk_open
            || self.storage_open
            || self.removed_open
        {
            return None;
        }
        let (profile, pid, boot) = self.connectivity_target()?;
        Some(Target {
            id: profile.id,
            port: profile.port,
            pid,
            boot,
        })
    }

    pub(super) fn resource_subscription(&self) -> Subscription<Message> {
        let Some(target) = self.resource_target() else {
            return Subscription::none();
        };
        Subscription::run_with_id(
            ("android-usage", target.clone()),
            stream::unfold(
                (self.backend.clone(), target, false),
                |(backend, target, wait)| async move {
                    if wait {
                        tokio::time::sleep(Duration::from_millis(2500)).await;
                    }
                    let usage = backend.android_usage(target.port, &target.boot).await;
                    let reading = Reading {
                        target: target.clone(),
                        at: Instant::now(),
                        usage,
                    };
                    Some((Message::Resources(reading), (backend, target, true)))
                },
            ),
        )
    }

    pub(super) fn record_resources(&mut self, reading: Reading) {
        if self.resource_target().as_ref() == Some(&reading.target) {
            self.resources = Some(reading);
        }
    }

    pub(super) fn android_usage(&self, id: &str) -> Option<&AndroidUsage> {
        let reading = self.resources.as_ref()?;
        if reading.target.id != id
            || reading.at.elapsed() > Duration::from_secs(6)
            || self.resource_target()? != reading.target
        {
            return None;
        }
        reading.usage.as_ref()
    }
}

#[test]
fn resources_follow_visible_diagnostics_and_current_boot() {
    let (mut hub, _) = Hub::new();
    let id = "hub-test".to_owned();
    let profile = Profile::standard(id.clone(), "A".into(), 5584);
    hub.state = Some(Snapshot {
        profiles: vec![profile],
        android_versions: BTreeMap::new(),
        runtime: BTreeMap::from([(
            id.clone(),
            android_hub_domain::Runtime {
                pid: Some(123),
                cpu_percent: None,
                rss_kib: None,
            },
        )]),
    });
    hub.selected = Some(id.clone());
    hub.stale = false;
    hub.busy = false;
    hub.settings_open = true;
    hub.boot_checks.insert(
        id.clone(),
        lifecycle::BootCheck {
            pid: 123,
            epoch: 0,
            since: Instant::now(),
            finished: true,
            compact_on_ready: false,
            result: Some(Ok(android_hub_infrastructure::BootObservation {
                boot_id: "boot-a".into(),
                completed: true,
            })),
        },
    );
    assert!(hub.resource_target().is_none());
    hub.settings_diagnostics_open = true;
    let reading = Reading {
        target: hub.resource_target().unwrap(),
        at: Instant::now(),
        usage: Some(AndroidUsage {
            cpu_percent: Some(25.),
            memory_mib: Some((512, 2048)),
        }),
    };
    hub.record_resources(reading.clone());
    assert_eq!(hub.android_usage(&id), reading.usage.as_ref());
    assert!(hub.android_usage("other").is_none());
    hub.minimized = true;
    assert!(hub.resource_target().is_none());
    hub.minimized = false;
    hub.boot_checks.get_mut(&id).unwrap().result =
        Some(Ok(android_hub_infrastructure::BootObservation {
            boot_id: "boot-b".into(),
            completed: true,
        }));
    assert!(hub.android_usage(&id).is_none());
    hub.resources = None;
    hub.record_resources(reading);
    assert!(hub.resources.is_none());
}
