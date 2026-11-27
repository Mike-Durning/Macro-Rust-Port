use super::draft::Draft;
use crate::devices::DeviceSelection;
use leptos::prelude::*;
use macro_core::naga::{
    bindings::MouseBinding,
    model::{MouseChange, MouseSnapshot},
    profiles::MouseProfile,
};

#[derive(Clone, Copy)]
pub struct MouseModel {
    pub devices: DeviceSelection,
    pub draft: RwSignal<Draft>,
    pub selected: RwSignal<usize>,
    pub busy: RwSignal<bool>,
    pub message: RwSignal<String>,
    pub error: RwSignal<bool>,
    pub profiles: RwSignal<Vec<MouseProfile>>,
    pub profile_id: RwSignal<String>,
    pub profile_name: RwSignal<String>,
    pub(super) baseline: RwSignal<Option<MouseSnapshot>>,
    pub(super) pending: RwSignal<Vec<MouseChange>>,
    pub(super) blocked: RwSignal<bool>,
    pub(super) profiles_loaded: RwSignal<bool>,
}

impl MouseModel {
    pub fn new(devices: DeviceSelection) -> Self {
        let model = Self {
            devices,
            draft: RwSignal::new(Draft::default()),
            selected: RwSignal::new(0),
            busy: RwSignal::new(false),
            message: RwSignal::new("Connecting to your mouse…".into()),
            error: RwSignal::new(false),
            profiles: RwSignal::new(Vec::new()),
            profile_id: RwSignal::new(String::new()),
            profile_name: RwSignal::new("Current mouse".into()),
            baseline: RwSignal::new(None),
            pending: RwSignal::new(Vec::new()),
            blocked: RwSignal::new(false),
            profiles_loaded: RwSignal::new(false),
        };
        let seen_read = RwSignal::new(0u64);
        Effect::new(move || {
            let status = devices.mouse.get();
            let epoch = status.read_generation;
            if status.snapshot.is_none() {
                if let Some(error) = status.error {
                    model.error.set(true);
                    model
                        .message
                        .set(format!("{error} Retrying every 3 seconds."));
                }
                if model.baseline.get_untracked().is_some() {
                    model.baseline.set(None);
                    model.pending.set(Vec::new());
                    model.blocked.set(true);
                    model.error.set(true);
                    model
                        .message
                        .set("Mouse disconnected. Retrying every 3 seconds.".into());
                }
                return;
            }
            let fresh = epoch != seen_read.get_untracked();
            let initial =
                model.baseline.get_untracked().is_none() && !model.blocked.get_untracked();
            if (fresh || initial) && !model.busy.get_untracked() {
                seen_read.set(epoch);
                if let Some(snapshot) = status.snapshot {
                    model
                        .draft
                        .set(Draft::from_snapshot(&snapshot, status.last_lighting_color));
                    model.baseline.set(Some(snapshot));
                    model.pending.set(Vec::new());
                    model.blocked.set(false);
                    model.error.set(false);
                    model.restore_profile_identity();
                    model.message.set("Ready".into());
                }
            }
        });
        model.load_profiles();
        model
    }

    pub fn ready(self) -> bool {
        self.baseline.with(|s| s.is_some())
            && self.profiles_loaded.get()
            && !self.blocked.get()
            && !self.devices.busy.get()
            && self.devices.mouse.with(|s| s.connection.is_some())
    }

    pub fn edit(self, change: MouseChange) {
        if let Some(error) = self.profile_name_error() {
            self.error.set(true);
            self.message.set(error);
            return;
        }
        if let Err(error) = change.validate() {
            if matches!(&change, MouseChange::Binding {control,..} if *control<18) && self.ready() {
                self.draft.update(|draft| draft.change(&change));
                self.pending
                    .update(|p| p.retain(|old| old.key() != change.key()));
            }
            self.error.set(true);
            self.message.set(error);
            return;
        }
        if !self.ready() {
            return;
        }
        self.draft.update(|draft| draft.change(&change));
        self.pending.update(|pending| {
            pending.retain(|old| old.key() != change.key());
            pending.push(change);
        });
        self.flush();
    }

    pub fn binding(self) -> MouseBinding {
        self.draft.with(|d| d.bindings[self.selected.get()].clone())
    }

    pub fn set_binding(self, binding: MouseBinding) {
        self.edit(MouseChange::Binding {
            control: self.selected.get_untracked(),
            binding,
        });
    }

    pub fn clear_input_error(self, message: &str) {
        if !self.blocked.get_untracked() && self.message.get_untracked() == message {
            self.error.set(false);
            self.message
                .set("Edits apply automatically to your mouse.".into());
        }
    }
}
