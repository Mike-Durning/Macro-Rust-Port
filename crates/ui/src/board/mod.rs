mod controls;
mod orientation;

use crate::state::Model;
use controls::{Control, Encoders};
use leptos::prelude::*;
use orientation::Orientation;

#[component]
pub fn Board() -> impl IntoView {
    let orientation = RwSignal::new(Orientation::load());
    view! {
        <section class="card board-panel" aria-label="Board controls">
            <div class="board-toolbar"><label>"Orientation"
                <select aria-label="Board orientation" prop:value=move||orientation.get().degrees().to_string()
                    on:change=move|e|{
                        let next = Orientation::from_degrees(event_target_value(&e).parse().unwrap_or(0));
                        orientation.set(next);
                        next.save();
                    }>
                    {[(0,"0° · knobs right"),(90,"90° · knobs bottom"),(180,"180° · knobs left"),(270,"270° · knobs top")]
                        .into_iter().map(|(degrees,label)|view!{
                            <option value=degrees.to_string() selected=move||orientation.get().degrees()==degrees>{label}</option>
                        }).collect_view()}
                </select>
            </label></div>
            <div class="physical-board" data-orientation=move||orientation.get().degrees().to_string()>
                {(0..16).map(|slot|view!{
                    <Control index=slot position=Signal::derive(move||orientation.get().key_position(slot))/>
                }).collect_view()}
                <Encoders/>
            </div>
        </section>
    }
}
