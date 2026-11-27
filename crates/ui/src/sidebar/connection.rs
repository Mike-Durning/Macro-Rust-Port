use super::preferences::SidebarPreferences;
use crate::{
    devices::{DeviceKind, DeviceSelection, MouseModel},
    lifecycle::Lifecycle,
    state::Model,
};
use leptos::prelude::*;

#[component]
pub(super) fn DeviceConnection(preferences: RwSignal<SidebarPreferences>) -> impl IntoView {
    let m = expect_context::<Model>();
    let devices = expect_context::<DeviceSelection>();
    let mouse = expect_context::<MouseModel>();
    let lifecycle = expect_context::<Lifecycle>();
    let connected = move || {
        if lifecycle.locked() {
            return false;
        }
        if devices.is_mouse() {
            devices.mouse.with(|s| s.snapshot.is_some())
        } else {
            m.server.with(|s| s.snapshot.is_some())
        }
    };
    let status = move || {
        if lifecycle.stopped.get() {
            return "Service stopped";
        }
        if lifecycle.pending.get() {
            return "Shutting down…";
        }
        if devices.is_mouse() {
            if devices.busy.get() {
                "Connecting…"
            } else if connected() {
                "Connected"
            } else {
                "Disconnected · retrying"
            }
        } else if connected() {
            "Connected"
        } else {
            "Disconnected · retrying"
        }
    };
    let toggle_label = move || {
        if preferences.get().collapsed {
            "Expand sidebar"
        } else {
            "Collapse sidebar"
        }
    };
    view! {
        <div class="sidebar-device">
            <div class="sidebar-device-heading">
                <div class="sidebar-device-copy">
                    <select class="device-select" aria-label="Device"
                        prop:value=move||devices.selected.get().value()
                        disabled=move||lifecycle.locked()||m.busy.get()||devices.busy.get()||mouse.busy.get()
                        on:change=move|ev|devices.select(&event_target_value(&ev))>
                        <option value=DeviceKind::Keyboard.value()>"SIDE-KEYBOARD"</option>
                        <option value=DeviceKind::NagaX.value()>"Razer Naga X"</option>
                    </select>
                </div>
                <button type="button" class="sidebar-toggle" aria-label=toggle_label title=toggle_label
                    aria-expanded=move||(!preferences.get().collapsed).to_string() aria-controls="profiles-content"
                    on:click=move|_|{
                        preferences.update(|p|p.collapsed=!p.collapsed);
                        preferences.get_untracked().save();
                    }>
                    <svg viewBox="0 0 20 20" aria-hidden="true" width="16" height="16">
                        <rect x="2.5" y="3" width="15" height="14" rx="2"/>
                        <path d="M7 3v14"/>
                        <path d=move||if preferences.get().collapsed{"m10 7 3 3-3 3"}else{"m13 7-3 3 3 3"}/>
                    </svg>
                </button>
            </div>
            <div class="board-connection" class:connected=connected>
                <span class="status-dot" role="img" aria-label=move||format!("{}: {}",
                    if devices.is_mouse(){"Razer Naga X"}else{"SIDE-KEYBOARD"},status())></span>
                <small class="sidebar-status-label" role="status" aria-live="polite">{status}</small>
            </div>
        </div>
    }
}
