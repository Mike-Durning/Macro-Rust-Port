mod app;
mod board;
mod devices;
mod editor;
mod lifecycle;
mod lighting;
mod profiles;
mod sidebar;
mod state;
mod widgets;

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    leptos::mount::mount_to_body(app::App);
}
