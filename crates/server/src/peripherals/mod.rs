mod discovery;
mod inspect;
mod naga_x;
mod profile_transaction;
mod profiles;
mod settings;
mod snapshot;
mod transaction;
mod transport;
pub use inspect::inspect;
#[cfg(test)]
mod hardware_tests;

use hidapi::HidApi;
use macro_core::peripherals::PeripheralStatus;

pub struct Registry {
    session: Option<naga_x::Session>,
    status: PeripheralStatus,
    write_blocked: bool,
    read_requested: bool,
    pub profiles: crate::storage::mouse::MouseStore,
}

impl Registry {
    pub fn new(data: std::path::PathBuf) -> anyhow::Result<Self> {
        Ok(Self {
            session: None,
            status: PeripheralStatus::default(),
            write_blocked: false,
            read_requested: false,
            profiles: crate::storage::mouse::MouseStore::new(data)?,
        })
    }

    pub fn status(&self) -> PeripheralStatus {
        self.status.clone()
    }

    pub fn poll(&mut self) -> PeripheralStatus {
        match HidApi::new() {
            Ok(api) => {
                self.status.interfaces = api
                    .device_list()
                    .filter(|d| discovery::is_naga_x(d))
                    .count();
                if let Some(session) = &self.session {
                    let present = api
                        .device_list()
                        .any(|d| d.path() == session.path.as_c_str());
                    if !present || session.check().is_err() {
                        self.session = None;
                        self.status.connection = None;
                        self.status.snapshot = None;
                        self.status.last_lighting_color = None;
                        self.status.error =
                            Some("Naga X disconnected. Reconnect it and try again.".into());
                    }
                }
                if self.read_requested || self.session.is_none() || self.status.snapshot.is_none() {
                    self.open_and_read(&api);
                }
            }
            Err(error) => {
                self.session = None;
                self.status = PeripheralStatus {
                    read_generation: self.status.read_generation,
                    error: Some(format!("Could not enumerate Windows HID devices: {error}")),
                    ..Default::default()
                };
            }
        }
        self.status.clone()
    }

    pub fn request_read(&mut self) {
        self.read_requested = true;
    }

    pub fn connect(&mut self) -> PeripheralStatus {
        match HidApi::new() {
            Ok(api) => self.open_and_read(&api),
            Err(error) => self.status.error = Some(format!("{error:#}")),
        }
        self.status.clone()
    }

    fn open_and_read(&mut self, api: &HidApi) {
        // Reconnection only reads; it never sends a setting or replays an edit.
        if self.session.is_some() {
            self.read_settings();
            return;
        }
        let result = naga_x::Session::open(api);
        match result {
            Ok(session) => {
                self.status.last_lighting_color = None;
                self.status.connection = Some(session.identity.clone());
                self.status.error = None;
                self.session = Some(session);
                self.read_settings();
            }
            Err(error) => self.status.error = Some(format!("{error:#}")),
        }
    }
}
