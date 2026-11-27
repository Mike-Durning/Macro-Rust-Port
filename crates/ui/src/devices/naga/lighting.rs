use super::state::MouseModel;
use crate::lighting::{Brightness, BrightnessControl, Color, ColorControl};
use leptos::prelude::*;
use macro_core::naga::model::MouseChange;

#[component]
pub fn MouseLighting() -> impl IntoView {
    let m = expect_context::<MouseModel>();
    let update = move |level| {
        m.edit(MouseChange::Lighting {
            color: m.draft.with_untracked(|d| d.color),
            level,
        })
    };
    let color = ColorControl {
        id: "mouse-lighting-color",
        value: Signal::derive(move || {
            m.draft
                .with(|d| d.color.map(|[r, g, b]| format!("#{r:02X}{g:02X}{b:02X}")))
        }),
        editable: Signal::derive(move || m.ready()),
        on_change: Callback::new(move |hex: String| {
            if let Ok(rgb) = u32::from_str_radix(&hex[1..], 16) {
                m.edit(MouseChange::Lighting {
                    color: Some([(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8]),
                    level: m.draft.with_untracked(|d| d.brightness),
                });
            }
        }),
    };
    let brightness = BrightnessControl {
        id: "mouse-brightness",
        label: "Mouse brightness",
        value: Signal::derive(move || m.draft.with(|d| d.brightness)),
        disabled: Signal::derive(move || !m.ready()),
        on_change: Callback::new(update),
    };
    view! {
        <section class="mouse-lighting" aria-label="Mouse lighting">
            <div class="lighting-controls">
                <label><span class="lighting-label">"Effect"</span>
                    <select aria-label="Mouse lighting effect" disabled><option>"Solid"</option></select>
                </label>
                <Color control=color/>
                <label><span class="lighting-label">"Speed"</span>
                    <input type="range" min="0" max="4" value="0" aria-label="Mouse effect speed" disabled/>
                </label>
                <Brightness control=brightness/>
            </div>
        </section>
    }
}
