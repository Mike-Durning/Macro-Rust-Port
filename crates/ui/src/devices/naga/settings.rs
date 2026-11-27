use super::{lighting::MouseLighting, state::MouseModel};
use leptos::prelude::*;
use macro_core::naga::model::MouseChange;

#[component]
pub fn MouseSettings() -> impl IntoView {
    let m = expect_context::<MouseModel>();
    let commit_dpi = move |value: String| match value.parse::<u16>() {
        Ok(dpi) if (100..=18000).contains(&dpi) => {
            m.clear_input_error("Enter a DPI from 100 to 18000.");
            if m.draft.with_untracked(|d| d.dpi) != dpi {
                m.edit(MouseChange::Dpi { dpi });
            }
        }
        _ => {
            m.error.set(true);
            m.message.set("Enter a DPI from 100 to 18000.".into());
        }
    };
    view! {
        <section class="card mouse-settings" aria-label="Mouse settings">
            <fieldset disabled=move||!m.ready()><div class="mouse-settings-grid">
                <label>"Wired polling rate"
                    <select aria-label="Wired polling rate" prop:value=move||m.draft.with(|d|d.polling_rate.to_string())
                        on:change=move|ev|if let Ok(hz)=event_target_value(&ev).parse(){m.edit(MouseChange::PollingRate{hz});}>
                        <option value="125">"125 Hz"</option><option value="500">"500 Hz"</option><option value="1000">"1000 Hz"</option>
                    </select><small>"Default · 1000 Hz"</small>
                </label>
                <label>"DPI"
                    <input type="number" min="100" max="18000" step="100" aria-label="Mouse DPI"
                        prop:value=move||m.draft.with(|d|d.dpi.to_string())
                        on:blur=move|ev|commit_dpi(event_target_value(&ev))
                        on:keydown=move|ev|if ev.key()=="Enter" {commit_dpi(event_target_value(&ev));}/>
                    <small>"100–18000 · default 1000"</small>
                </label>
            </div>
            <MouseLighting/></fieldset>
        </section>
    }
}
