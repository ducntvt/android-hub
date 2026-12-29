extern crate block;

use block::ConcreteBlock;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn copied_callback_survives_stack_and_releases_capture_once() {
    let value = Arc::new(AtomicUsize::new(0));
    let callback = {
        let capture = Arc::clone(&value);
        let stack = ConcreteBlock::new(move |n: usize| capture.store(n, Ordering::Release));
        let heap = stack.copy();
        let retained = heap.clone();
        drop(heap);
        retained
    };
    // The block above accepts a single usize and owns its thread-safe capture.
    unsafe { callback.call((42,)) };
    assert_eq!(value.load(Ordering::Acquire), 42);
    drop(callback);
    assert_eq!(Arc::strong_count(&value), 1);
}
