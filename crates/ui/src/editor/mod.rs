mod macros;
use crate::{
    state::Model,
    widgets::{KeySelect, MediaSelect, Modifiers},
};
use leptos::prelude::*;
use macro_core::{
    bindings::{Binding, MacroStep},
    control_name,
};

fn kind(binding: &Binding) -> &'static str {
    match binding {
        Binding::Unassigned => "clear",
        Binding::Hotkey { .. } => "hotkey",
        Binding::Media { .. } => "media",
        Binding::Macro { .. } => "macro",
        Binding::Raw { .. } => "raw",
    }
}

#[component]
pub fn Editor() -> impl IntoView {
    let m = expect_context::<Model>();
    view! {
        <section class="card assignment-panel"><div class="section-heading"><h2>{move||control_name(m.selected.get())}</h2><span class="slot-label">{move||format!("{:02}",m.selected.get()+1)}</span></div>
            <fieldset disabled=move||m.editing_disabled()><div class="binding-types" role="group" aria-label="Assignment type">
                {[("hotkey","Shortcut"),("media","Media"),("macro","Macro"),("clear","Clear")].into_iter().map(|(id,label)|view!{
                    <button class:active=move||kind(&m.binding())==id on:click=move|_|m.set_binding(match id {
                        "hotkey"=>Binding::Hotkey {modifiers:0,key:104},"media"=>Binding::Media {usage:0xE9},
                        "macro"=>Binding::Macro {steps:vec![MacroStep::Text {text:String::new()}]},_=>Binding::Unassigned,
                    })>{label}</button>
                }).collect_view()}
            </div>
            <Show when=move||matches!(m.binding(),Binding::Hotkey{..})><div class="binding-fields">
                <label>"Key"<KeySelect value=Signal::derive(move||match m.binding(){Binding::Hotkey{key,..}=>key,_=>104})
                    on_change=Callback::new(move|key|if let Binding::Hotkey{modifiers,..}=m.binding(){m.set_binding(Binding::Hotkey {modifiers,key})})/></label>
                <label>"Modifiers"</label><Modifiers value=Signal::derive(move||match m.binding(){Binding::Hotkey{modifiers,..}=>modifiers,_=>0})
                    on_change=Callback::new(move|modifiers|if let Binding::Hotkey{key,..}=m.binding(){m.set_binding(Binding::Hotkey {modifiers,key})})/>
                <p class="hint">"Use any key from F1 to F24, with any combination of left or right modifiers."</p>
            </div></Show>
            <Show when=move||matches!(m.binding(),Binding::Media{..})><div class="binding-fields"><label>"Media action"
                <MediaSelect value=Signal::derive(move||match m.binding(){Binding::Media{usage}=>usage,_=>0xE9})
                    on_change=Callback::new(move|usage|m.set_binding(Binding::Media {usage}))/></label><p class="hint">"Stored on the board. Works with this app closed."</p></div></Show>
            <Show when=move||matches!(m.binding(),Binding::Macro{..})><macros::MacroEditor/></Show>
            <Show when=move||matches!(m.binding(),Binding::Unassigned)><div class="empty-assignment"><span>"＋"</span><h3>"An open possibility"</h3><p>"Choose Shortcut, Media or Macro to assign this control."</p></div></Show>
            <Show when=move||matches!(m.binding(),Binding::Raw{..})><p class="hint">"This control contains an unsupported binding. Its exact bytes will be preserved until you choose a new assignment."</p></Show>
            </fieldset><div class="binding-preview"><small>{move||if m.has_pending_changes(){"PENDING CHANGES"}else{"ASSIGNMENT"}}</small><strong>{move||m.binding().label()}</strong></div>
        </section>
    }
}
