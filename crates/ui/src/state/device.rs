use super::*;
impl Model {
    pub fn load(self) {
        self.task(async move {
            let state: AppState = get("/api/state").await?;
            let applied: Option<Profile> = get("/api/applied-profile").await?;
            let profile = applied.or_else(|| {
                state.snapshot.as_ref().map(|snapshot| {
                    let mut profile = Profile::from_snapshot(snapshot);
                    profile.name =
                        macro_core::profile_names::available_name(&profile.name, &state.profiles);
                    profile
                })
            });
            if let Some(profile) = profile {
                self.draft.set(profile);
            }
            self.baseline.set(state.snapshot.clone());
            self.read_generation.set(state.read_generation);
            let message = state
                .device_error
                .clone()
                .unwrap_or("Edits apply automatically.".into());
            self.server.set(state);
            Ok(message)
        });
    }
    pub fn poll(self) {
        if self.busy.get_untracked() || self.polling.get_untracked() {
            return;
        }
        self.polling.set(true);
        let epoch = self.epoch.get_untracked();
        leptos::task::spawn_local(async move {
            if let Ok(state) = get::<AppState>("/api/state").await
                && !self.busy.get_untracked()
                && self.epoch.get_untracked() == epoch
            {
                let reconnected = state.read_generation != self.read_generation.get_untracked()
                    && state.snapshot.is_some();
                let disconnected = state.snapshot.is_none();
                self.read_generation.set(state.read_generation);
                self.server.set(state);
                if reconnected {
                    self.busy.set(true);
                    self.epoch.update(|e| *e += 1);
                    let applied: Result<Option<Profile>, _> = get("/api/applied-profile").await;
                    let snapshot = self.server.with_untracked(|s| s.snapshot.clone()).unwrap();
                    self.draft.set(applied.ok().flatten().unwrap_or_else(|| {
                        let mut profile = Profile::from_snapshot(&snapshot);
                        profile.name = self.available_profile_name(&profile.name);
                        profile
                    }));
                    self.baseline.set(Some(snapshot));
                    self.queue.update(|q| q.reset());
                    self.dirty.set(false);
                    self.error.set(false);
                    self.message
                        .set("Keyboard connected. Settings read.".into());
                    self.busy.set(false);
                } else if disconnected {
                    self.baseline.set(None);
                    self.queue.update(|q| {
                        q.reset();
                        q.blocked = true;
                    });
                    self.message
                        .set("Keyboard disconnected. Retrying every 3 seconds.".into());
                }
            }
            self.polling.set(false);
        });
    }
}
