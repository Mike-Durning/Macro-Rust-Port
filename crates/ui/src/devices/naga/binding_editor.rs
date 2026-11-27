use super::state::MouseModel;
use leptos::prelude::*;
use macro_core::{
    catalog,
    naga::{
        bindings::{MOUSE_ACTIONS, MouseBinding},
        controls::{control_name, default_function},
    },
};

#[component]
pub fn MouseBindingEditor() -> impl IntoView {
    let m = expect_context::<MouseModel>();
    let kind = move || match m.binding() {
        MouseBinding::Keyboard { .. } => "keyboard",
        MouseBinding::Mouse { .. } => "mouse",
        MouseBinding::Media { .. } => "media",
        MouseBinding::CycleDpi => "cycle",
        MouseBinding::Disabled => "disabled",
        MouseBinding::Preserved { .. } => "preserved",
    };
    view! {
        <section class="card mouse-binding-editor" aria-label="Mouse assignment editor">
            <p class="eyebrow">"ASSIGNMENT"</p><h2>{move||control_name(m.selected.get())}</h2>
            <fieldset disabled=move||!m.ready()>
                <label>"Action"
                    <select aria-label="Mouse assignment type" prop:value=kind on:change=move|ev|match event_target_value(&ev).as_str(){
                        "keyboard"=>m.set_binding(MouseBinding::Keyboard{modifiers:0,key:58}),
                        "mouse"=>m.set_binding(MouseBinding::Mouse{action:1}),
                        "media"=>m.set_binding(MouseBinding::Media{usage:0xe2}),
                        "cycle"=>m.set_binding(MouseBinding::CycleDpi),
                        "disabled"=>m.set_binding(MouseBinding::Disabled),_=>{},
                    }>
                        <option value="keyboard">"Keyboard shortcut"</option><option value="mouse">"Mouse function"</option>
                        <option value="media">"Media key"</option><option value="cycle">"Cycle DPI"</option>
                        <option value="disabled">"Disabled"</option><option value="preserved" disabled>"Current device function"</option>
                    </select>
                </label>
                <div hidden=move||kind()!="keyboard"><label>"Key"
                    <select aria-label="Mouse keyboard key" prop:value=move||match m.binding(){MouseBinding::Keyboard{key,..}=>key.to_string(),_=>"58".into()}
                        on:change=move|ev|if let Ok(key)=event_target_value(&ev).parse(){let modifiers=match m.binding(){MouseBinding::Keyboard{modifiers,..}=>modifiers,_=>0};m.set_binding(MouseBinding::Keyboard{modifiers,key});}>
                        <option value="0">"Modifier only"</option>
                        {catalog::keys().into_iter().map(|(key,name)|view!{<option value=key.to_string()>{name}</option>}).collect_view()}
                    </select></label>
                    <span class="mouse-modifier-label">"Modifiers"</span><div class="mouse-modifiers">
                        {catalog::MODIFIERS.into_iter().map(|(bit,name)|view!{
                            <label><input type="checkbox" aria-label=format!("Mouse {name}")
                                prop:checked=move||matches!(m.binding(),MouseBinding::Keyboard{modifiers,..} if modifiers&bit!=0)
                                on:change=move|ev|if let MouseBinding::Keyboard{mut modifiers,key}=m.binding(){
                                    if event_target_checked(&ev){modifiers|=bit;}else{modifiers&=!bit;}
                                    m.set_binding(MouseBinding::Keyboard{modifiers,key});
                                }/>{name}</label>
                        }).collect_view()}
                    </div><p class="hint">"F1–F24, regular keys and all eight left/right modifiers. Choose Modifier only to send the selected modifiers without a key."</p>
                </div>
                <label hidden=move||kind()!="mouse">"Mouse function"
                    <select aria-label="Mouse function" prop:value=move||match m.binding(){MouseBinding::Mouse{action}=>action.to_string(),_=>"1".into()}
                        on:change=move|ev|if let Ok(action)=event_target_value(&ev).parse(){m.set_binding(MouseBinding::Mouse{action});}>
                        {MOUSE_ACTIONS.into_iter().map(|(id,name)|view!{<option value=id.to_string()>{name}</option>}).collect_view()}
                    </select>
                </label>
                <label hidden=move||kind()!="media">"Media key"
                    <select aria-label="Mouse media key" prop:value=move||match m.binding(){MouseBinding::Media{usage}=>usage.to_string(),_=>"226".into()}
                        on:change=move|ev|if let Ok(usage)=event_target_value(&ev).parse(){m.set_binding(MouseBinding::Media{usage});}>
                        {catalog::MEDIA.into_iter().map(|(id,name)|view!{<option value=id.to_string()>{name}</option>}).collect_view()}
                    </select>
                </label>
                <p class="mouse-assignment-preview">{move||m.binding().label()}</p>
                <button type="button" class="button subtle full" on:click=move|_|m.set_binding(MouseBinding::from_function(default_function(m.selected.get_untracked())))>"Restore default binding"</button>
            </fieldset>
        </section>
    }
}
