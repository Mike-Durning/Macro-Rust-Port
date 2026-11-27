use crate::state::get;
use leptos::prelude::*;
use macro_core::peripherals::PeripheralStatus;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum DeviceKind {
    #[default]
    Keyboard,
    NagaX,
}

impl DeviceKind {
    pub fn value(self) -> &'static str {
        match self {
            Self::Keyboard => "side-keyboard",
            Self::NagaX => "naga-x",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "side-keyboard" => Some(Self::Keyboard),
            "naga-x" => Some(Self::NagaX),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
pub struct DeviceSelection {
    pub selected: RwSignal<DeviceKind>,
    pub mouse: RwSignal<PeripheralStatus>,
    pub busy: RwSignal<bool>,
    polling: RwSignal<bool>,
    applying: RwSignal<bool>,
    epoch: RwSignal<u64>,
}

impl DeviceSelection {
    pub fn new() -> Self {
        let selected = storage()
            .and_then(|s| s.get_item("macro-rust.selected-device").ok().flatten())
            .and_then(|s| DeviceKind::parse(&s))
            .unwrap_or_default();
        Self {
            selected: RwSignal::new(selected),
            mouse: RwSignal::new(PeripheralStatus::default()),
            busy: RwSignal::new(false),
            polling: RwSignal::new(false),
            applying: RwSignal::new(false),
            epoch: RwSignal::new(0),
        }
    }

    pub fn is_mouse(self) -> bool {
        self.selected.get() == DeviceKind::NagaX
    }

    pub fn select(self, value: &str) {
        let Some(selected) = DeviceKind::parse(value) else {
            return;
        };
        self.selected.set(selected);
        if let Some(storage) = storage() {
            let _ = storage.set_item("macro-rust.selected-device", selected.value());
        }
    }

    pub fn poll(self) {
        if self.busy.get_untracked()
            || self.polling.get_untracked()
            || self.applying.get_untracked()
        {
            return;
        }
        self.polling.set(true);
        let epoch = self.epoch.get_untracked();
        leptos::task::spawn_local(async move {
            let result = get("/api/devices/naga-x").await;
            if self.epoch.get_untracked() == epoch && !self.busy.get_untracked() {
                self.receive(result);
            }
            self.polling.set(false);
        });
    }

    fn receive(self, result: Result<PeripheralStatus, String>) {
        self.mouse
            .set(result.unwrap_or_else(|error| PeripheralStatus {
                error: Some(error),
                ..Default::default()
            }));
    }

    pub fn begin_apply(self) {
        self.epoch.update(|epoch| *epoch += 1);
        self.applying.set(true);
    }

    pub fn end_apply(self) {
        self.applying.set(false);
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}
