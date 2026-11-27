use crate::{
    state::Model,
    widgets::{KeySelect, MediaSelect, Modifiers},
};
use leptos::prelude::*;
use macro_core::bindings::MacroStep;

#[component]
pub fn Step(index: usize) -> impl IntoView {
    let m = expect_context::<Model>();
    let update = move |step: MacroStep| {
        m.edit_steps(|steps| {
            if let Some(old) = steps.get_mut(index) {
                *old = step
            }
        })
    };
    view! {
        <div class="macro-step"><div class="step-heading"><strong>{move||format!("{:02}  {}",index+1,match m.step(index){MacroStep::Hotkey{..}=>"Keystroke",MacroStep::Text{..}=>"Text",MacroStep::Delay{..}=>"Pause",MacroStep::Media{..}=>"Media"})}</strong>
            <div><button title="Move step up" aria-label="Move step up" disabled=index==0 on:click=move|_|m.edit_steps(|s|{if index>0{s.swap(index,index-1)}})>"↑"</button>
                <button title="Move step down" aria-label="Move step down" on:click=move|_|m.edit_steps(|s|{if index+1<s.len(){s.swap(index,index+1)}})>"↓"</button>
                <button title="Remove step" aria-label="Remove step" on:click=move|_|m.edit_steps(|s|{s.remove(index);})>"×"</button></div></div>
            <Show when=move||matches!(m.step(index),MacroStep::Hotkey{..})>
                <KeySelect value=Signal::derive(move||match m.step(index){MacroStep::Hotkey{key,..}=>key,_=>40})
                    on_change=Callback::new(move|key|if let MacroStep::Hotkey{modifiers,..}=m.step(index){update(MacroStep::Hotkey {modifiers,key})})/>
                <Modifiers value=Signal::derive(move||match m.step(index){MacroStep::Hotkey{modifiers,..}=>modifiers,_=>0})
                    on_change=Callback::new(move|modifiers|if let MacroStep::Hotkey{key,..}=m.step(index){update(MacroStep::Hotkey {modifiers,key})})/>
            </Show>
            <Show when=move||matches!(m.step(index),MacroStep::Text{..})>
                <textarea aria-label="Macro text" rows="3" maxlength="4096" placeholder="Text to type…" prop:value=move||match m.step(index){MacroStep::Text{text}=>text,_=>String::new()}
                    on:input=move|e|update(MacroStep::Text {text:event_target_value(&e)})></textarea>
            </Show>
            <Show when=move||matches!(m.step(index),MacroStep::Delay{..})>
                <label>"Milliseconds"<input type="number" aria-label="Pause milliseconds" min="0" max="60000" prop:value=move||match m.step(index){MacroStep::Delay{ms}=>ms,_=>0}
                    on:input=move|e|if let Ok(ms)=event_target_value(&e).parse(){update(MacroStep::Delay{ms})}/></label>
            </Show>
            <Show when=move||matches!(m.step(index),MacroStep::Media{..})>
                <MediaSelect value=Signal::derive(move||match m.step(index){MacroStep::Media{usage}=>usage,_=>0xCD})
                    on_change=Callback::new(move|usage|update(MacroStep::Media{usage}))/>
            </Show>
        </div>
    }
}
