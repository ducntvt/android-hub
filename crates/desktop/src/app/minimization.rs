//! AppKit notifications cover minimizing an already unfocused window.
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained, sel};
use objc2_app_kit::{
    NSApplication, NSWindowDidDeminiaturizeNotification, NSWindowDidMiniaturizeNotification,
    NSWindowStyleMask,
};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSObject};
use tokio::sync::Notify;

pub(super) static CHANGED: Notify = Notify::const_new();

define_class!(
    #[unsafe(super=NSObject)]
    #[thread_kind=MainThreadOnly]
    struct HubWindowObserver;
    impl HubWindowObserver {
        #[unsafe(method(windowChanged:))]
        fn window_changed(&self, _note:&NSNotification) {
            CHANGED.notify_one();
        }
    }
);

// Keep release behavior unchanged while the QA matrix is incomplete.
pub(super) fn enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        cfg!(debug_assertions)
            && std::env::var("ANDROID_HUB_ADAPTIVE_RENDERING").as_deref() == Ok("1")
    })
}

pub(super) struct Observer(Retained<HubWindowObserver>);
pub(super) fn install() -> Option<Observer> {
    if !enabled() {
        return None;
    }
    let mtm = MainThreadMarker::new()?;
    let center = NSNotificationCenter::defaultCenter();
    // SAFETY: NSObject init, selector accepts one notification, guard keeps
    // the observer alive on the main thread until it is unregistered.
    unsafe {
        let observer: Retained<HubWindowObserver> = msg_send![HubWindowObserver::alloc(mtm), init];
        for name in [
            NSWindowDidMiniaturizeNotification,
            NSWindowDidDeminiaturizeNotification,
        ] {
            center.addObserver_selector_name_object(
                &observer,
                sel!(windowChanged:),
                Some(name),
                None,
            );
        }
        Some(Observer(observer))
    }
}
impl Drop for Observer {
    fn drop(&mut self) {
        // SAFETY: same live observer registered by install.
        unsafe {
            NSNotificationCenter::defaultCenter().removeObserver(&self.0);
        }
    }
}

pub(super) fn current() -> bool {
    if !enabled() {
        return false;
    }
    let Some(mtm) = MainThreadMarker::new() else {
        return false;
    };
    // mainWindow can be nil while minimized. Fail open for ambiguous windows.
    let windows = NSApplication::sharedApplication(mtm).windows();
    let mut candidates = (0..windows.count())
        .map(|i| windows.objectAtIndex(i))
        .filter(|w| w.styleMask().contains(NSWindowStyleMask::Miniaturizable));
    candidates.next().is_some_and(|w| w.isMiniaturized()) && candidates.next().is_none()
}
