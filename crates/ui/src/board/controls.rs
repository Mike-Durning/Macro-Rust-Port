use super::*;
use macro_core::{KnobAction, control_name};

#[component]
pub(super) fn Encoders() -> impl IntoView {
    let m = expect_context::<Model>();
    view! {
        <div class="knob-stack">{(0..3).map(|knob|view!{
            <div class="encoder"><button class="encoder-press" class:selected=move||m.selected.get()==KnobAction::Press.slot(knob)
                title=format!("Knob {} press",knob+1) aria-label=format!("Knob {} press",knob+1)
                on:click=move|_|m.selected.set(KnobAction::Press.slot(knob))>
                <span class="knob-mark"></span><span>{knob+1}</span></button>
                <div class="encoder-actions">
                    <Control index=KnobAction::CounterClockwise.slot(knob)/>
                    <Control index=KnobAction::Clockwise.slot(knob)/>
                </div>
                <small>{move||m.draft.with(|p|p.bindings[KnobAction::Press.slot(knob)].label())}</small>
            </div>
        }).collect_view()}</div>
    }
}

#[component]
pub(super) fn Control(
    index: usize,
    #[prop(optional)] position: Option<Signal<(usize, usize)>>,
) -> impl IntoView {
    let m = expect_context::<Model>();
    let title = control_name(index);
    view! {
        <button class=if index<16 {"keycap"}else{"rotation"} class:selected=move||m.selected.get()==index
            style=move||position.map(|p|{let (row,col)=p.get();format!("grid-row:{row};grid-column:{col}")}).unwrap_or_default()
            aria-label=control_name(index) title=move||format!("{}: {}",title,m.draft.with(|p|p.bindings[index].label()))
            on:click=move|_|m.selected.set(index)>
            <span class="key-number">{if index<16 {(index+1).to_string()}else{KnobAction::from_slot(index).map(|action|action.symbol()).unwrap_or_default().into()}}</span>
            <span class="key-binding">{move||m.draft.with(|p|p.bindings[index].label())}</span>
        </button>
    }
}
