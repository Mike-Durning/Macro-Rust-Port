use crate::{
    device::{self, Board, LiveBoard},
    runtime::Runtime,
    storage::{Installed, Store},
};
use anyhow::{Context, ensure};
use macro_core::{
    bindings::Binding,
    model::{AppState, ApplyRequest, ApplyResponse, Profile, RenameProfileRequest, Snapshot},
};
use std::path::PathBuf;

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;

pub struct Service {
    pub store: Store,
    runtime: Runtime,
    installed: Option<Installed>,
    board: Option<LiveBoard>,
    snapshot: Option<Snapshot>,
    device_error: Option<String>,
    read_generation: u64,
    read_requested: bool,
}
impl Service {
    pub fn new(root: PathBuf) -> anyhow::Result<Self> {
        let store = Store::new(root)?;
        let installed = store.active()?;
        let mut service = Self {
            store,
            runtime: Runtime::new(),
            installed,
            board: None,
            snapshot: None,
            device_error: None,
            read_generation: 0,
            read_requested: false,
        };
        let _ = service.refresh();
        Ok(service)
    }
    pub fn state(&self) -> anyhow::Result<AppState> {
        Ok(AppState {
            read_generation: self.read_generation,
            snapshot: self.snapshot.clone(),
            profiles: self.store.list()?,
            active_profile: self
                .installed
                .as_ref()
                .filter(|i| Some(&i.snapshot) == self.snapshot.as_ref())
                .map(|i| i.profile.id.clone()),
            runtime: self.runtime.status(),
            device_error: self.device_error.clone(),
        })
    }
    pub fn poll_state(&mut self) -> anyhow::Result<AppState> {
        let current = self.snapshot.as_ref().map(|s| s.device.serial.clone());
        if self.read_requested
            || self.snapshot.is_none()
            || device::connected_serial().unwrap_or_default() != current
        {
            return self.refresh();
        }
        self.state()
    }
    pub fn request_read(&mut self) {
        self.read_requested = true;
    }

    pub fn refresh(&mut self) -> anyhow::Result<AppState> {
        self.read_requested = false;
        let read = (|| {
            if self.board.is_none() {
                self.board = Some(LiveBoard::open()?);
            }
            self.board.as_mut().unwrap().snapshot()
        })();
        match read {
            Ok(snapshot) => {
                self.read_generation += 1;
                self.snapshot = Some(snapshot);
                self.device_error = None;
            }
            Err(error) => {
                self.board = None;
                self.snapshot = None;
                self.device_error = Some(format!("{error:#}"));
            }
        }
        let bindings = self.current_bindings();
        self.runtime.configure(&bindings)?;
        self.state()
    }
    fn current_bindings(&self) -> Vec<Binding> {
        self.installed
            .as_ref()
            .filter(|i| Some(&i.snapshot) == self.snapshot.as_ref())
            .map(|i| i.profile.bindings.clone())
            .unwrap_or_default()
    }
    pub fn applied_profile(&self) -> Option<Profile> {
        self.installed
            .as_ref()
            .filter(|i| Some(&i.snapshot) == self.snapshot.as_ref())
            .map(|i| i.profile.clone())
    }
    pub fn apply(&mut self, request: ApplyRequest) -> anyhow::Result<ApplyResponse> {
        self.store.validate_save(&request.profile)?;
        let before = self
            .snapshot
            .clone()
            .context("Keyboard is reconnecting; wait for its settings before editing")?;
        ensure!(
            before == request.expected,
            "The board changed since the UI read it. Reconnecting before further edits."
        );
        let target = device::target(&request.profile, &before)?;
        let bindings_changed = self.current_bindings() != request.profile.bindings;
        let result = (|| {
            if bindings_changed {
                self.runtime.configure(&[])?;
            }
            let actual = if target == before {
                before.clone()
            } else {
                let board = self
                    .board
                    .as_mut()
                    .context("Board connection is unavailable")?;
                if target.entries == before.entries {
                    device::apply_lighting(board, &before, &target)?
                } else {
                    device::apply(board, &before, &target)?
                }
            };
            let profile = self.store.save(request.profile)?;
            if bindings_changed {
                self.runtime.configure(&profile.bindings)?;
            }
            let installed = Installed {
                profile: profile.clone(),
                snapshot: actual.clone(),
            };
            self.store.set_active(&installed)?;
            self.installed = Some(installed);
            self.snapshot = Some(actual);
            self.device_error = None;
            Ok(profile)
        })();
        match result {
            Ok(profile) => Ok(ApplyResponse {
                profile,
                state: self.state()?,
            }),
            Err(error) => {
                // No backup writes, mutation retries or automatic restoration.
                self.board = None;
                self.snapshot = None;
                self.device_error = Some(format!("{error:#}"));
                self.runtime.configure(&[])?;
                Err(error)
            }
        }
    }
    pub fn rename_profile(&mut self, request: RenameProfileRequest) -> anyhow::Result<Profile> {
        let mut profile = self.store.load(&request.id)?;
        profile.name = request.name;
        let profile = self.store.save(profile)?;
        if let Some(installed) = self
            .installed
            .as_ref()
            .filter(|i| i.profile.id == profile.id)
        {
            let mut installed = installed.clone();
            // Keep installed bindings/snapshot, even if the saved preset has offline edits.
            installed.profile.name = profile.name.clone();
            self.store.set_active(&installed)?;
            self.installed = Some(installed);
        }
        Ok(profile)
    }
    pub fn delete(&self, id: &str) -> anyhow::Result<()> {
        // The installed copy retains current board settings and host macros.
        self.store.delete(id)
    }
    pub fn cancel(&self) {
        self.runtime.cancel();
    }
}
