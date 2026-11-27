use super::{color_model::ColorControl, color_value::ColorFormat, copy_color};
use leptos::prelude::*;
use web_sys::HtmlInputElement;

fn commit(control: ColorControl, format: ColorFormat, input: HtmlInputElement, report: bool) {
    if !control.editable.get_untracked() {
        return;
    }
    let Some(hex) = format.normalize(&input.value()) else {
        input.set_custom_validity(format.validation());
        if report {
            input.report_validity();
        }
        return;
    };
    input.set_custom_validity("");
    control.commit(hex);
    input.set_value(&control.display(format));
}

fn copy(control: ColorControl, format: ColorFormat, feedback: RwSignal<&'static str>) {
    if let Some(hex) = control.value.get_untracked() {
        copy_color::write(&format.clipboard(&hex), feedback);
    }
}

#[component]
pub fn ColorCode(control: ColorControl, format: ColorFormat) -> impl IntoView {
    let feedback = RwSignal::new("");
    Effect::new(move |_| {
        control.value.get();
        control.editable.get();
        feedback.set("");
    });
    view! {
        <div class="color-code-row">
            <input type="text" class="color-code" aria-label=format.label()
                title=format.validation() autocomplete="off" spellcheck="false"
                readonly=move||!control.editable.get()
                placeholder=format.placeholder()
                prop:value=move||control.display(format)
                on:focus=move|e|{event_target::<HtmlInputElement>(&e).select();feedback.set("");}
                on:input=move|e|{event_target::<HtmlInputElement>(&e).set_custom_validity("");feedback.set("");}
                on:paste=move|e|{
                    let input=event_target::<HtmlInputElement>(&e);
                    if !input.read_only()
                        && let Some(data)=e.clipboard_data()
                        && let Ok(text)=data.get_data("text/plain") {
                        e.prevent_default();
                        input.set_value(&text);
                        input.set_custom_validity("");
                        feedback.set("");
                    }
                }
                on:blur=move|e|{commit(control,format,event_target::<HtmlInputElement>(&e),false);}
                on:keydown=move|e|{
                    if e.key()=="Enter" {
                        e.prevent_default();
                        commit(control,format,event_target::<HtmlInputElement>(&e),true);
                    } else if e.key()=="Escape" {
                        let input=event_target::<HtmlInputElement>(&e);
                        input.set_custom_validity("");
                        input.set_value(&control.display(format));
                    }
                }/>
            <button type="button" class="color-copy" aria-label=format.copy_label()
                title=move||if feedback.get()=="Copied" {"Copied"}else{format.copy_label()}
                disabled=move||control.value.with(|v|v.is_none())
                on:click=move |_|copy(control,format,feedback)>
                <Show when=move||feedback.get()=="Copied" fallback=||view!{
                    <svg viewBox="0 0 24 24" aria-hidden="true"><rect x="8" y="8" width="12" height="13" rx="2"/><path d="M16 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h3"/></svg>
                }><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m5 12 4 4L19 6"/></svg></Show>
            </button>
            <span class="color-copy-feedback" role="status">{move||feedback.get()}</span>
        </div>
    }
}
