use crate::state::Model;
use leptos::prelude::*;
mod brightness;
mod color;
mod color_code;
mod color_model;
mod color_value;
mod copy_color;
mod percentage;

pub use brightness::{Brightness, BrightnessControl};
pub use color::Color;
pub use color_model::ColorControl;

#[component]
pub fn Lighting() -> impl IntoView {
    let m = expect_context::<Model>();
    let mode = move || m.draft.with(|p| p.lighting.mode);
    let color = ColorControl {
        id: "keyboard-lighting-color",
        value: Signal::derive(move || {
            m.draft
                .with(|p| (p.lighting.mode != 4).then(|| p.lighting.color_hex()))
        }),
        editable: Signal::derive(move || !m.editing_disabled() && !matches!(mode(), 0 | 4)),
        on_change: Callback::new(move |hex: String| m.edit(|p| p.lighting.set_color(&hex))),
    };
    let brightness = BrightnessControl {
        id: "keyboard-brightness",
        label: "Brightness",
        value: Signal::derive(move || {
            m.draft.with(|p| {
                if p.lighting.mode == 0 {
                    0
                } else {
                    p.lighting.value
                }
            })
        }),
        disabled: Signal::derive(move || m.editing_disabled() || mode() == 4),
        on_change: Callback::new(move |value| {
            m.edit(|p| {
                p.lighting.value = value;
                if value > 0 && p.lighting.mode == 0 {
                    p.lighting.mode = 1;
                }
            })
        }),
    };
    view! {
        <section class="card lighting-panel" aria-label="Lighting">
            <fieldset disabled=move||m.editing_disabled()><div class="lighting-controls">
                <label><span class="lighting-label">"Effect"</span><select aria-label="Lighting effect" prop:value=move||mode().to_string() on:change=move|e|{
                    if let Ok(mode)=event_target_value(&e).parse() {m.edit(|p|{p.lighting.mode=mode;if mode==4{p.lighting.speed=p.lighting.speed.min(2)}});}
                }>{[(0,"Off"),(1,"Solid"),(2,"Breathing"),(3,"Blink"),(4,"Tide")].into_iter().map(|(id,name)|view!{<option value=id.to_string() selected=move||mode()==id>{name}</option>}).collect_view()}</select></label>
                <Color control=color/>
                <label><span class="lighting-label">"Speed"</span><input type="range" min="0" max=move||if mode()==4 {"2"}else{"4"} aria-label="Effect speed" disabled=move||mode()<=1
                    prop:value=move||m.draft.with(|p|p.lighting.speed.to_string()) on:input=move|e|if let Ok(speed)=event_target_value(&e).parse(){m.edit(|p|p.lighting.speed=speed)}/></label>
                <Brightness control=brightness/>
            </div></fieldset><Show when=move||mode()==4><p class="hint">"Tide uses the board’s built-in color cycle and brightness."</p></Show>
        </section>
    }
}
