use super::{binding_editor::MouseBindingEditor, controls::MouseControls, settings::MouseSettings};
use leptos::prelude::*;

#[component]
pub fn MouseWorkspace() -> impl IntoView {
    view! {
        <section class="mouse-workspace" aria-label="Razer Naga X editor">
            <div class="mouse-layout"><div class="mouse-overview"><MouseControls/><MouseSettings/></div><MouseBindingEditor/></div>
        </section>
    }
}
