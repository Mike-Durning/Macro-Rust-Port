use crate::api::{Shared, peripherals::SharedPeripherals};
use std::time::Duration;

/// Keep device recovery alive even when the browser configurator is closed.
pub fn start(service: Shared, peripherals: SharedPeripherals) {
    tokio::spawn(async move {
        let mut timer = tokio::time::interval(Duration::from_secs(3));
        timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            timer.tick().await;
            let service = service.clone();
            let peripherals = peripherals.clone();
            let results = tokio::join!(
                tokio::task::spawn_blocking(move || {
                    if let Ok(mut service) = service.lock() {
                        let _ = service.poll_state();
                    }
                }),
                tokio::task::spawn_blocking(move || {
                    if let Ok(mut peripherals) = peripherals.lock() {
                        peripherals.poll();
                    }
                }),
            );
            if let (Err(error), _) | (_, Err(error)) = results {
                tracing::error!(%error, "Device connection monitor failed");
            }
        }
    });
}
