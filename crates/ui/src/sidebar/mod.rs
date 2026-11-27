mod connection;
mod preferences;
mod resize_handle;
mod shutdown;

use crate::devices::{DeviceSelection, MouseProfiles};
use crate::lifecycle::Lifecycle;
use crate::profiles::Profiles;
use leptos::prelude::*;
use preferences::SidebarPreferences;

#[component]
pub fn Sidebar() -> impl IntoView {
    let preferences = RwSignal::new(SidebarPreferences::load());
    let devices = expect_context::<DeviceSelection>();
    let lifecycle = expect_context::<Lifecycle>();
    view! {
        <aside id="profiles-sidebar" class="sidebar" aria-label="Devices and profiles"
            class:collapsed=move||preferences.get().collapsed
            style=move||format!("--sidebar-width:{}px",preferences.get().width)>
            <connection::DeviceConnection preferences/>
            <div id="profiles-content" class="sidebar-content" hidden=move||preferences.get().collapsed
                inert=move||lifecycle.locked()>
                <div hidden=move||devices.is_mouse()><Profiles/></div>
                <div hidden=move||!devices.is_mouse()><MouseProfiles/></div>
            </div>
            <shutdown::ShutdownButton/>
            <resize_handle::ResizeHandle preferences/>
        </aside>
    }
}
