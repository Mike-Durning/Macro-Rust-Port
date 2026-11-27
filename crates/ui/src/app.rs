use crate::devices::{DeviceSelection, MouseModel, MouseWorkspace};
use crate::lifecycle::Lifecycle;
use crate::{board::Board, editor::Editor, lighting::Lighting, sidebar::Sidebar, state::Model};
use leptos::prelude::*;

#[component]
pub fn App() -> impl IntoView {
    let model = Model::new();
    let devices = DeviceSelection::new();
    let lifecycle = Lifecycle::new();
    provide_context(model);
    provide_context(devices);
    provide_context(lifecycle);
    provide_context(MouseModel::new(devices));
    model.load();
    devices.poll();
    let interval = set_interval_with_handle(
        move || {
            if lifecycle.locked() {
                return;
            }
            model.poll();
            devices.poll();
        },
        std::time::Duration::from_secs(3),
    )
    .ok();
    on_cleanup(move || {
        if let Some(handle) = interval {
            handle.clear();
        }
    });
    view! {
        <div class="workspace"><Sidebar/><main inert=move||lifecycle.locked()>
            <div class="editor-layout" hidden=move||devices.is_mouse()>
                <div class="board-column"><Board/><Lighting/></div><Editor/>
            </div>
            <div hidden=move||!devices.is_mouse()><MouseWorkspace/></div>
        </main></div>
    }
}
