use super::state::MouseModel;
use leptos::prelude::*;
use macro_core::naga::controls::control_name;

#[component]
pub fn MouseControls() -> impl IntoView {
    let m = expect_context::<MouseModel>();
    let side = RwSignal::new(true);
    view! {
        <section class="card mouse-controls" aria-label="Mouse controls">
            <div class="mouse-view-tabs" role="tablist" aria-label="Mouse view">
                <button type="button" role="tab" aria-selected=move||side.get().to_string() class:selected=move||side.get()
                    on:click=move|_|{side.set(true);if m.selected.get_untracked()>=12 {m.selected.set(0);}}>"Side buttons · 1–12"</button>
                <button type="button" role="tab" aria-selected=move||(!side.get()).to_string() class:selected=move||!side.get()
                    on:click=move|_|{side.set(false);if m.selected.get_untracked()<12 {m.selected.set(12);}}>"Main controls · 6"</button>
            </div>
            <div class="mouse-photo">
                <img src=move||if side.get(){"/images/naga-x-side.png"}else{"/images/naga-x-top.png"}
                    alt=move||if side.get(){"Razer Naga X with its twelve numbered side buttons"}else{"Razer Naga X showing left, right, wheel and cycle controls"}/>
                <For each=move||if side.get(){(0..12).collect::<Vec<_>>()}else{(12..18).collect()}
                    key=|index|*index children=move|index|{
                        let (x,y)=hotspot(index);
                        view! {<button type="button" class="mouse-hotspot" class:selected=move||m.selected.get()==index
                            style=format!("left:{x}%;top:{y}%") aria-label=format!("Select {}",control_name(index))
                            aria-pressed=move||(m.selected.get()==index).to_string() title=control_name(index)
                            on:click=move|_|m.selected.set(index)>{if index<12 {(index+1).to_string()}else{["L","R","●","↑","↓","⟳"][index-12].into()}}</button>}
                    }/>
            </div>
            <div class="mouse-control-list" role="group" aria-label="Physical mouse controls">
                <For each=move||if side.get(){(0..12).collect::<Vec<_>>()}else{(12..18).collect()}
                    key=|index|*index children=move|index|view! {
                        <button type="button" class="mouse-control" class:selected=move||m.selected.get()==index
                            aria-label=control_name(index) aria-pressed=move||(m.selected.get()==index).to_string()
                            on:click=move|_|m.selected.set(index)>
                            <span>{control_name(index)}</span><strong>{move||m.draft.with(|d|d.bindings[index].label())}</strong>
                        </button>
                    }/>
            </div>
        </section>
    }
}

fn hotspot(index: usize) -> (f32, f32) {
    if index < 12 {
        (
            if index < 6 { 22.65 } else { 77.35 },
            9.05 + (index % 6) as f32 * 15.83,
        )
    } else {
        [
            (18.4, 9.5),
            (65.8, 9.5),
            (18.4, 25.0),
            (65.8, 25.0),
            (65.8, 40.5),
            (65.8, 55.5),
        ][index - 12]
    }
}
