use leptos::prelude::*;
use macro_core::catalog;

#[component]
pub fn KeySelect(value: Signal<u8>, on_change: Callback<u8>) -> impl IntoView {
    view! {<select aria-label="Key" prop:value=move||value.get().to_string() on:change=move|e|if let Ok(v)=event_target_value(&e).parse(){on_change.run(v)}>
        {catalog::keys().into_iter().map(|(key,label)|view!{<option value=key.to_string() selected=move||value.get()==key>{label}</option>}).collect_view()}
    </select>}
}
#[component]
pub fn Modifiers(value: Signal<u8>, on_change: Callback<u8>) -> impl IntoView {
    view! {<div class="modifier-grid">{catalog::MODIFIERS.into_iter().map(|(bit,label)|view!{
        <label class="modifier" class:checked=move||value.get()&bit!=0><input type="checkbox" prop:checked=move||value.get()&bit!=0
            on:change=move|_|on_change.run(value.get_untracked()^bit)/>{label}</label>
    }).collect_view()}</div>}
}
#[component]
pub fn MediaSelect(value: Signal<u16>, on_change: Callback<u16>) -> impl IntoView {
    view! {<select aria-label="Media action" prop:value=move||value.get().to_string() on:change=move|e|if let Ok(v)=event_target_value(&e).parse(){on_change.run(v)}>
        {catalog::MEDIA.into_iter().map(|(id,name)|view!{<option value=id.to_string() selected=move||value.get()==id>{name}</option>}).collect_view()}
    </select>}
}
