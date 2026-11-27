use super::{color_code::ColorCode, color_model::ColorControl, color_value::ColorFormat};
use leptos::prelude::*;

#[component]
pub fn Color(control: ColorControl) -> impl IntoView {
    view! {
        <div class="color-field">
            <label class="lighting-label" for=control.id>"Color"</label>
            <div class="color-control">
                <input id=control.id type="color" class="color-swatch"
                    class:color-unset=move||control.value.with(|v|v.is_none())
                    aria-label="Open color picker" title="Choose a color"
                    disabled=move||!control.editable.get()
                    prop:value=move||control.value.get().unwrap_or_else(||"#00ff00".into())
                    on:input=move|e|control.commit(event_target_value(&e))/>
                <div class="color-codes">
                    <ColorCode control format=ColorFormat::Rgb/>
                    <ColorCode control format=ColorFormat::Hex/>
                </div>
            </div>
        </div>
    }
}
