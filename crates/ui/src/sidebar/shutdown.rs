use crate::{
    devices::{DeviceSelection, MouseModel},
    lifecycle::Lifecycle,
    state::Model,
};
use leptos::prelude::*;

#[component]
pub(super) fn ShutdownButton() -> impl IntoView {
    let lifecycle = expect_context::<Lifecycle>();
    let model = expect_context::<Model>();
    let mouse = expect_context::<MouseModel>();
    let devices = expect_context::<DeviceSelection>();
    let disabled =
        move || lifecycle.locked() || model.busy.get() || mouse.busy.get() || devices.busy.get();
    let label = move || {
        if lifecycle.stopped.get() {
            "Stopped"
        } else if lifecycle.pending.get() {
            "Shutting down…"
        } else {
            "Shut down"
        }
    };
    view! {
        <footer class="sidebar-footer">
            <button type="button" class="shutdown-button" aria-label=label
                title="Close the local port and stop background macros" disabled=disabled
                on:click=move|_|if !disabled(){lifecycle.shut_down()}>
                <svg viewBox="0 0 20 20" width="16" height="16" aria-hidden="true">
                    <path d="M10 2v7M5.5 4.8a7 7 0 1 0 9 0"/>
                </svg>
                <span class="shutdown-label">{label}</span>
            </button>
            <p class="shutdown-message" role="status" aria-live="polite"
                class:error=move||lifecycle.error.with(|e|e.is_some())>
                {move||lifecycle.error.get().unwrap_or_else(||if lifecycle.stopped.get(){
                    "Service stopped. You can close this tab.".into()
                }else{String::new()})}
            </p>
        </footer>
    }
}
