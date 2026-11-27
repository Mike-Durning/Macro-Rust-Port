use tokio::sync::watch;

#[derive(Clone)]
pub struct Shutdown(watch::Sender<bool>);

impl Shutdown {
    pub fn new() -> Self {
        Self(watch::channel(false).0)
    }

    pub fn request(&self) {
        self.0.send_replace(true);
    }

    pub async fn requested(self) {
        tokio::select! {
            _ = self.wait() => {},
            _ = platform_signal() => {},
        }
        tracing::info!("Stopping the local service");
    }

    async fn wait(&self) {
        let mut receiver = self.0.subscribe();
        while !*receiver.borrow_and_update() {
            if receiver.changed().await.is_err() {
                break;
            }
        }
    }
}

/// cargo-leptos sends CTRL_BREAK_EVENT when restarting the native Windows child.
async fn platform_signal() {
    #[cfg(windows)]
    {
        let mut interrupt = tokio::signal::windows::ctrl_c().expect("Ctrl+C handler");
        let mut restart = tokio::signal::windows::ctrl_break().expect("Ctrl+Break handler");
        tokio::select! {
            _ = interrupt.recv() => {},
            _ = restart.recv() => {},
        }
    }
    #[cfg(not(windows))]
    let _ = tokio::signal::ctrl_c().await;
}

#[cfg(test)]
mod tests {
    use super::Shutdown;
    use std::time::Duration;

    #[tokio::test]
    async fn requests_are_latched_before_the_server_starts_waiting() {
        let shutdown = Shutdown::new();
        shutdown.request();
        shutdown.request();
        tokio::time::timeout(Duration::from_millis(100), shutdown.wait())
            .await
            .expect("Repeated shutdown requests remain acknowledged");
    }

    #[tokio::test]
    async fn a_cloned_handle_wakes_the_running_server() {
        let shutdown = Shutdown::new();
        let requester = shutdown.clone();
        tokio::time::timeout(Duration::from_millis(100), async {
            tokio::join!(shutdown.wait(), async move { requester.request() });
        })
        .await
        .expect("The API handle must wake graceful shutdown");
    }
}
