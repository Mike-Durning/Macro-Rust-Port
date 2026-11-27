mod step;
use crate::state::Model;
use leptos::prelude::*;
use macro_core::bindings::{Binding, MacroStep};

#[component]
pub fn MacroEditor() -> impl IntoView {
    let m = expect_context::<Model>();
    let add_kind = RwSignal::new("hotkey".to_string());
    view! {
        <div class="macro-editor"><p class="hint">"A sequence of keystrokes, text and pauses. Runs locally while this app is open; release the key to start."</p>
            <div class="macro-steps"><For each=move||match m.binding(){Binding::Macro{steps}=>(0..steps.len()).collect::<Vec<_>>(),_=>Vec::new()}
                key=|index|*index children=move|index|view!{<step::Step index=index/>}/></div>
            <div class="add-step"><select aria-label="New macro step type" on:change=move|e|add_kind.set(event_target_value(&e))>
                <option value="hotkey">"Keystroke"</option><option value="text">"Text"</option><option value="delay">"Pause"</option><option value="media">"Media"</option></select>
                <button class="button" on:click=move|_|{
                    let step=match add_kind.get_untracked().as_str(){"text"=>MacroStep::Text{text:String::new()},"delay"=>MacroStep::Delay{ms:250},"media"=>MacroStep::Media{usage:0xCD},_=>MacroStep::Hotkey{modifiers:0,key:40}};
                    m.edit_steps(|steps|if steps.len()<64{steps.push(step)});
                }>"+ Add step"</button></div><p class="hint">"Up to 64 steps · 60 seconds of pauses · 4096 text characters"</p>
        </div>
    }
}
