//! Optional per-session QA counters. Never retain pixels or input contents.
use super::{Latest, runtime};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

#[derive(Default)]
pub(super) struct Metrics {
    sequence: u64,
    pending: Option<Instant>,
    last_take: Option<Instant>,
    restored: Option<(Instant, u64)>,
    sample: Sample,
}

#[derive(Default)]
struct Sample {
    received: u64,
    replaced: u64,
    bytes: u64,
    errors: u64,
    recoveries: u64,
    age: Vec<u64>,
    gap: Vec<u64>,
    ack: Vec<u64>,
    queue: Vec<u64>,
    merged: u64,
    fresh: Vec<u64>,
}

impl Metrics {
    pub(super) fn receive(&mut self, bytes: usize, recovery: bool) {
        self.sequence += 1;
        self.sample.received += 1;
        self.sample.bytes += bytes as u64;
        self.sample.replaced += self.pending.replace(Instant::now()).is_some() as u64;
        self.sample.recoveries += recovery as u64;
    }
    pub(super) fn error(&mut self) {
        self.pending = None;
        self.last_take = None;
        self.sample.errors += 1;
    }
    pub(super) fn visibility(&mut self, minimized: bool) {
        self.last_take = None;
        self.restored = (!minimized).then(|| (Instant::now(), self.sequence));
    }

    pub(super) fn take(&mut self) {
        if let Some(start) = self.pending.take() {
            let now = Instant::now();
            if let Some((since, seq)) = self.restored
                && self.sequence > seq
            {
                self.sample.fresh.push((now - since).as_micros() as u64);
                self.restored = None;
            }
            self.sample.age.push((now - start).as_micros() as u64);
            if let Some(prev) = self.last_take.replace(now) {
                self.sample.gap.push((now - prev).as_micros() as u64);
            }
        }
    }
    pub(super) fn ack(&mut self, wait: Duration, rpc: Duration, merged: u64) {
        self.sample.queue.push(wait.as_micros() as u64);
        self.sample.ack.push(rpc.as_micros() as u64);
        self.sample.merged += merged;
    }
}

fn percentile(values: &mut [u64], p: usize) -> Option<u64> {
    values.sort_unstable();
    values
        .get((values.len() * p).div_ceil(100).checked_sub(1)?)
        .copied()
}

pub(super) fn start(shared: &Arc<Mutex<Latest>>, pid: u32) -> bool {
    if !cfg!(debug_assertions) || std::env::var("ANDROID_HUB_FRAME_METRICS").as_deref() != Ok("1") {
        return false;
    }
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let session = NEXT.fetch_add(1, Ordering::Relaxed);
    shared.lock().unwrap().metrics = Some(Box::default());
    let weak = Arc::downgrade(shared);
    runtime().spawn(async move {
        let mut last = Instant::now();
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let (mut s, sequence, pending, minimized) = {
                let Some(shared) = weak.upgrade() else { break };
                let mut state = shared.lock().unwrap();
                let m = state.metrics.as_mut().unwrap();
                (
                    std::mem::take(&mut m.sample),
                    m.sequence,
                    m.pending.is_some(),
                    state.minimized,
                )
            };
            let now = Instant::now();
            let record = serde_json::json!({
                "session": session,
                "pid": pid,
                "ms": (now - last).as_millis(),
                "minimized": minimized,
                "sequence": sequence,
                "pending": pending,
                "received": s.received,
                "bytes": s.bytes,
                "replaced": s.replaced,
                "taken": s.age.len(),
                "errors": s.errors,
                "recoveries": s.recoveries,
                "age_p50_us": percentile(&mut s.age, 50),
                "age_p95_us": percentile(&mut s.age, 95),
                "gap_p95_us": percentile(&mut s.gap, 95),
                "acks": s.ack.len(),
                "merged_moves": s.merged,
                "queue_p50_us": percentile(&mut s.queue, 50),
                "queue_p95_us": percentile(&mut s.queue, 95),
                "rpc_p50_us": percentile(&mut s.ack, 50),
                "rpc_p95_us": percentile(&mut s.ack, 95),
                "restore_fresh_us": s.fresh,
            });
            eprintln!("FRAME_METRICS {record}");
            last = now;
        }
    });
    true
}

#[test]
fn coalescing_errors_and_empty_samples() {
    let mut m = Metrics::default();
    m.receive(4, false);
    m.receive(8, false);
    m.take();
    m.take();
    m.receive(4, false);
    m.error();
    m.receive(4, true);
    m.take();
    assert_eq!(
        (
            m.sequence,
            m.sample.bytes,
            m.sample.replaced,
            m.sample.age.len()
        ),
        (4, 20, 1, 2)
    );
    assert_eq!((m.sample.errors, m.sample.recoveries), (1, 1));
    assert_eq!(percentile(&mut m.sample.gap, 95), None);
    assert_eq!(percentile(&mut [3, 1, 2], 95), Some(3));
}

#[test]
fn pending_pixels_do_not_count_as_fresh_after_restore() {
    let mut m = Metrics::default();
    m.visibility(true);
    m.receive(4, false);
    m.visibility(false);
    m.take();
    assert!(m.sample.fresh.is_empty());
    for _ in 0..2 {
        m.receive(4, false);
        m.take();
    }
    assert_eq!(m.sample.fresh.len(), 1);
}
