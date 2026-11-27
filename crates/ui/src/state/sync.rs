use super::*;

impl Model {
    pub fn queue_apply(self) {
        self.queue.update(|q| q.request());
        if !self.queue.get_untracked().blocked {
            self.error.set(false);
            self.message.set("Waiting to sync…".into());
        }
        self.flush_pending();
    }

    pub(super) fn flush_pending(self) {
        let queue = self.queue.get_untracked();
        if self.busy.get_untracked() || !queue.ready() {
            return;
        }
        let revision = queue.revision;
        let profile = self.draft.get_untracked();
        if let Err(error) = self.validate_draft() {
            self.error.set(true);
            self.message
                .set(format!("Finish this edit to sync: {error}"));
            return;
        }
        if self.server.with_untracked(|s| s.snapshot.is_none()) {
            self.message
                .set("Board disconnected. Changes are waiting to sync.".into());
            return;
        }
        let Some(expected) = self.baseline.get_untracked() else {
            self.error.set(true);
            self.message
                .set("Waiting for the connected keyboard's settings to be read.".into());
            return;
        };
        self.busy.set(true);
        self.applying.set(true);
        self.epoch.update(|e| *e += 1);
        self.error.set(false);
        self.message.set("Saving to board…".into());
        leptos::task::spawn_local(async move {
            let result: Result<ApplyResponse, _> =
                post("/api/apply", &ApplyRequest { profile, expected }).await;
            match result {
                Ok(result) => {
                    self.baseline.set(result.state.snapshot.clone());
                    self.server.set(result.state);
                    let mut current = false;
                    self.queue.update(|q| current = q.complete(revision));
                    // Keep typed spaces and newer input; the server assigns the profile ID.
                    self.draft.update(|p| p.id = result.profile.id);
                    if current {
                        self.dirty.set(false);
                    }
                    self.message.set("Saved to board.".into());
                }
                Err(error) => {
                    // Failed mutations are never retried by queued edits or a reconnect.
                    self.queue.update(|q| q.blocked = true);
                    if let Ok(state) = get("/api/state").await {
                        self.server.set(state);
                    }
                    self.error.set(true);
                    self.message.set(format!(
                        "Auto-apply stopped: {error} Reconnecting; pending edits will be discarded."
                    ));
                }
            }
            self.applying.set(false);
            self.busy.set(false);
            self.flush_pending();
        });
    }

    pub fn editing_disabled(self) -> bool {
        self.busy.get() && !self.applying.get()
    }

    pub fn has_pending_changes(self) -> bool {
        self.queue.with(|q| q.pending)
    }
}
