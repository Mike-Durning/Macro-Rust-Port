use leptos::prelude::*;
use macro_core::{
    bindings::{Binding, MacroStep},
    lighting::LightingSettings,
    model::*,
};
mod apply_queue;
mod device;
mod network;
mod profiles;
mod sync;
pub use network::{get, post};

#[derive(Clone, Copy)]
pub struct Model {
    pub server: RwSignal<AppState>,
    pub draft: RwSignal<Profile>,
    pub selected: RwSignal<usize>,
    pub busy: RwSignal<bool>,
    pub dirty: RwSignal<bool>,
    pub message: RwSignal<String>,
    pub error: RwSignal<bool>,
    pub applying: RwSignal<bool>,
    baseline: RwSignal<Option<Snapshot>>,
    queue: RwSignal<apply_queue::ApplyQueue>,
    epoch: RwSignal<u64>,
    read_generation: RwSignal<u64>,
    polling: RwSignal<bool>,
}
impl Model {
    pub fn new() -> Self {
        Self {
            server: RwSignal::new(AppState::default()),
            draft: RwSignal::new(Profile {
                format_version: 1,
                id: String::new(),
                name: "New profile".into(),
                bindings: vec![Binding::Unassigned; 25],
                lighting: LightingSettings {
                    mode: 1,
                    speed: 2,
                    hue: 150,
                    saturation: 180,
                    value: 190,
                },
            }),
            selected: RwSignal::new(0),
            busy: RwSignal::new(false),
            dirty: RwSignal::new(false),
            message: RwSignal::new("Reading your board…".into()),
            error: RwSignal::new(false),
            applying: RwSignal::new(false),
            baseline: RwSignal::new(None),
            queue: RwSignal::new(apply_queue::ApplyQueue::default()),
            epoch: RwSignal::new(0),
            read_generation: RwSignal::new(0),
            polling: RwSignal::new(false),
        }
    }
    pub fn edit(self, f: impl FnOnce(&mut Profile)) {
        let before = self.draft.get_untracked();
        self.draft.update(f);
        if self.draft.get_untracked() == before {
            return;
        }
        self.dirty.set(true);
        self.queue_apply();
    }
    pub fn binding(self) -> Binding {
        self.draft.with(|p| p.bindings[self.selected.get()].clone())
    }
    pub fn set_binding(self, binding: Binding) {
        self.edit(|p| p.bindings[self.selected.get_untracked()] = binding);
    }
    pub fn step(self, index: usize) -> MacroStep {
        match self.binding() {
            Binding::Macro { steps } => steps.get(index).cloned(),
            _ => None,
        }
        .unwrap_or(MacroStep::Delay { ms: 0 })
    }
    pub fn edit_steps(self, f: impl FnOnce(&mut Vec<MacroStep>)) {
        self.edit(|p| {
            if let Binding::Macro { steps } = &mut p.bindings[self.selected.get_untracked()] {
                f(steps)
            }
        });
    }
    pub fn task(self, future: impl std::future::Future<Output = Result<String, String>> + 'static) {
        if self.busy.get_untracked() {
            return;
        }
        let sync_error = self
            .queue
            .get_untracked()
            .blocked
            .then(|| self.message.get_untracked());
        self.busy.set(true);
        self.epoch.update(|e| *e += 1);
        self.error.set(false);
        self.message.set("Working…".into());
        leptos::task::spawn_local(async move {
            match future.await {
                Ok(message) => {
                    self.error.set(false);
                    self.message.set(message);
                }
                Err(error) => {
                    self.error.set(true);
                    self.message.set(error);
                }
            }
            if self.queue.get_untracked().blocked
                && let Some(error) = sync_error
            {
                self.error.set(true);
                self.message.set(error);
            }
            self.busy.set(false);
            self.flush_pending();
        });
    }
}
