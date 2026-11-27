use crate::state::Model;
use leptos::prelude::*;

#[component]
pub fn StatusNotice() -> impl IntoView {
    let m = expect_context::<Model>();
    view! {
        <div class="notice profile-status" class:error=move||m.error.get()
            class:offline=move||!m.busy.get()&&!m.error.get()&&m.server.with(|s|s.snapshot.is_none())
            aria-hidden="true" title=move||m.message.get()>
            <span class="notice-symbol">
                {move||match status_label(m){"Ready"=>"✓","Error"=>"!","Offline"=>"○",_=>"◌"}}
            </span>
            <span>{move||status_label(m)}</span>
        </div>
        <p class="profile-status-detail" class:error=move||m.error.get()
            role="status" aria-live="polite" aria-atomic="true">{move||m.message.get()}</p>
    }
}

fn status_label(m: Model) -> &'static str {
    if m.busy.get() {
        if m.applying.get() {
            "Saving"
        } else {
            "Working"
        }
    } else if m.error.get() {
        "Error"
    } else if m.server.with(|s| s.snapshot.is_none()) {
        "Offline"
    } else if m.has_pending_changes() {
        "Pending"
    } else {
        "Ready"
    }
}
