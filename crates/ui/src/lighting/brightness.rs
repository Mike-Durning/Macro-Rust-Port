use super::percentage;
use leptos::prelude::*;
use web_sys::HtmlInputElement;

#[derive(Clone, Copy)]
pub struct BrightnessControl {
    pub id: &'static str,
    pub label: &'static str,
    pub value: Signal<u8>,
    pub disabled: Signal<bool>,
    pub on_change: Callback<u8>,
}

fn commit(control: BrightnessControl, input: HtmlInputElement, report_error: bool) {
    if control.disabled.get_untracked() {
        return;
    }
    let Some(value) = percentage::parse(&input.value()) else {
        input.set_custom_validity("Enter a percentage from 0.00 to 100.00.");
        if report_error {
            input.report_validity();
        }
        return;
    };
    input.set_custom_validity("");
    if value != control.value.get_untracked() {
        control.on_change.run(value);
    }
    // Display the actual hardware level, including its lowest nonzero step.
    input.set_value(&percentage::format(control.value.get_untracked()));
}

#[component]
pub fn Brightness(control: BrightnessControl) -> impl IntoView {
    view! {
        <label class="brightness-label" for=control.id><span class="lighting-label">"Brightness"</span>
            <div class="brightness-control">
                <input id=control.id type="number" aria-label=control.label
                    min="0" max="100" step="0.01" inputmode="decimal"
                    title="0.00–100.00%. Press Enter or leave the field to apply."
                    disabled=move||control.disabled.get()
                    prop:value=move||percentage::format(control.value.get())
                    on:input=move|e|{event_target::<HtmlInputElement>(&e).set_custom_validity("");}
                    on:blur=move|e|{commit(control,event_target::<HtmlInputElement>(&e),false);}
                    on:keydown=move|e|{
                        if e.key()=="Enter" {
                            e.prevent_default();
                            commit(control,event_target::<HtmlInputElement>(&e),true);
                        } else if e.key()=="Escape" {
                            let input=event_target::<HtmlInputElement>(&e);
                            input.set_custom_validity("");
                            input.set_value(&percentage::format(control.value.get_untracked()));
                        }
                    }/>
                <span aria-hidden="true">"%"</span>
            </div>
        </label>
    }
}
