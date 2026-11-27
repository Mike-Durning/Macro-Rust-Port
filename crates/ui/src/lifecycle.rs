use crate::state::post;
use leptos::prelude::*;

#[derive(Clone, Copy)]
pub struct Lifecycle {
    pub pending: RwSignal<bool>,
    pub stopped: RwSignal<bool>,
    pub error: RwSignal<Option<String>>,
}

impl Lifecycle {
    pub fn new() -> Self {
        Self {
            pending: RwSignal::new(false),
            stopped: RwSignal::new(false),
            error: RwSignal::new(None),
        }
    }

    pub fn locked(self) -> bool {
        self.pending.get() || self.stopped.get()
    }

    pub fn shut_down(self) {
        if self.locked() {
            return;
        }
        self.pending.set(true);
        self.error.set(None);
        leptos::task::spawn_local(async move {
            match post::<()>("/api/shutdown", &()).await {
                Ok(()) => {
                    self.stopped.set(true);
                    if let Some(window) = web_sys::window()
                        && let Ok(event) = web_sys::Event::new("macro-rust-shutdown")
                    {
                        let _ = window.dispatch_event(&event);
                    }
                }
                Err(error) => self.error.set(Some(error)),
            }
            self.pending.set(false);
        });
    }
}
