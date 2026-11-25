//! Session-owned tasks. Completion means workers have been joined, not detached.
use std::{future::Future, time::Duration};
use tokio::{sync::oneshot, task::JoinHandle};

#[derive(Default)]
pub(super) struct Workers {
    tasks: Vec<JoinHandle<()>>,
}
impl Workers {
    pub fn spawn<T: Send + 'static>(
        &mut self,
        future: impl Future<Output = T> + Send + 'static,
    ) -> oneshot::Receiver<T> {
        let (send, receive) = oneshot::channel();
        self.tasks.push(tokio::spawn(async move {
            let _ = send.send(future.await);
        }));
        receive
    }
    pub fn blocking<T: Send + 'static>(
        &mut self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> oneshot::Receiver<T> {
        let (send, receive) = oneshot::channel();
        self.tasks.push(tokio::task::spawn_blocking(move || {
            let _ = send.send(work());
        }));
        receive
    }
    pub async fn finish(&mut self) -> Result<(), String> {
        // Capture has dropped its senders/sockets and control was closed first.
        // Async readers may still be idle, so cancel them. A running native
        // decoder cannot be forcibly interrupted; report a bounded failure.
        for task in &self.tasks {
            task.abort();
        }
        let result = tokio::time::timeout(Duration::from_secs(3), async {
            let mut failed = false;
            for task in &mut self.tasks {
                match task.await {
                    Ok(()) => {}
                    Err(error) if error.is_cancelled() => {}
                    Err(_) => failed = true,
                }
            }
            if failed {
                Err("Phone stream worker failed during shutdown".into())
            } else {
                Ok(())
            }
        })
        .await
        .unwrap_or_else(|_| Err("Phone decoder shutdown timed out".into()));
        self.tasks.clear();
        result
    }
}
impl Drop for Workers {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };

    #[tokio::test]
    async fn finish_cancels_and_joins_owned_idle_reader() {
        struct Released(Arc<AtomicBool>);
        impl Drop for Released {
            fn drop(&mut self) {
                self.0.store(true, Ordering::SeqCst);
            }
        }
        let released = Arc::new(AtomicBool::new(false));
        let guard = Released(released.clone());
        let mut tasks = Workers::default();
        let result = tasks.spawn(async move {
            let _guard = guard;
            std::future::pending::<()>().await;
        });
        tokio::task::yield_now().await;
        tasks.finish().await.unwrap();
        assert!(released.load(Ordering::SeqCst));
        assert!(result.await.is_err());
    }

    #[tokio::test]
    async fn finish_waits_for_blocking_worker_after_channel_closes() {
        let mut tasks = Workers::default();
        let (send, mut receive) = tokio::sync::mpsc::channel::<()>(1);
        let (started, ready) = oneshot::channel();
        let result = tasks.blocking(move || {
            let _ = started.send(());
            receive.blocking_recv().is_none()
        });
        ready.await.unwrap();
        drop(send);
        tasks.finish().await.unwrap();
        assert!(result.await.unwrap());
    }
}
