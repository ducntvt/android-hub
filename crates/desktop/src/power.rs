//! Observe host sleep/wake; never request sleep or change power settings.
use std::sync::{Arc, OnceLock};
use tokio::sync::Notify;
static CHANGES: OnceLock<Arc<Notify>> = OnceLock::new();
pub fn changes() -> Arc<Notify> {
    CHANGES.get_or_init(|| Arc::new(Notify::new())).clone()
}

#[cfg(target_os = "macos")]
mod native {
    use super::*;
    use objc2::{MainThreadOnly, define_class, msg_send, rc::Retained, sel};
    use objc2_app_kit::{
        NSWorkspace, NSWorkspaceDidWakeNotification, NSWorkspaceWillSleepNotification,
    };
    use objc2_foundation::{NSNotification, NSNotificationCenter, NSObject, NSObjectProtocol};

    define_class!(
        // NSObject has no additional subclass requirements. Notifications only
        // enqueue an event; callbacks never block AppKit or manipulate the phone.
        #[unsafe(super = NSObject)]
        #[thread_kind = MainThreadOnly]
        struct Observer;
        unsafe impl NSObjectProtocol for Observer {}
        impl Observer {
            #[unsafe(method(powerChanged:))]
            fn power_changed(&self, _: &NSNotification) {
                if let Some(changes) = CHANGES.get() { changes.notify_one(); }
            }
        }
    );
    pub struct Registration {
        observer: Retained<Observer>,
        center: Retained<NSNotificationCenter>,
    }
    impl Drop for Registration {
        fn drop(&mut self) {
            // The exact observer remains alive until registration is removed.
            unsafe {
                self.center.removeObserver(&self.observer);
            }
        }
    }
    pub fn install() -> Registration {
        changes();
        let mtm = objc2::MainThreadMarker::new().expect("power observer on main thread");
        let observer: Retained<Observer> = unsafe { msg_send![Observer::alloc(mtm), init] };
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        unsafe {
            for name in [
                NSWorkspaceWillSleepNotification,
                NSWorkspaceDidWakeNotification,
            ] {
                center.addObserver_selector_name_object(
                    &observer,
                    sel!(powerChanged:),
                    Some(name),
                    None,
                );
            }
        }
        Registration { observer, center }
    }
}
#[cfg(target_os = "macos")]
pub use native::install;
#[cfg(not(target_os = "macos"))]
pub fn install() {}
