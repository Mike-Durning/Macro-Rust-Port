use super::preferences::{MAX_WIDTH, MIN_WIDTH, SidebarPreferences};
use leptos::prelude::*;

#[component]
pub(super) fn ResizeHandle(preferences: RwSignal<SidebarPreferences>) -> impl IntoView {
    let handle = NodeRef::<leptos::html::Div>::new();
    let drag = RwSignal::new(None::<(i32, i32)>);
    let finish = move || {
        if drag.get_untracked().is_some() {
            drag.set(None);
            preferences.get_untracked().save();
        }
    };
    view! {
        <div node_ref=handle class="sidebar-resize" class:dragging=move||drag.get().is_some()
            role="separator" aria-label="Resize sidebar" aria-orientation="vertical"
            aria-controls="profiles-sidebar" aria-valuemin=MIN_WIDTH aria-valuemax=MAX_WIDTH
            aria-valuenow=move||preferences.get().width tabindex="0"
            aria-valuetext=move||format!("{} pixels",preferences.get().width)
            hidden=move||preferences.get().collapsed
            title="Drag to resize · Arrow keys adjust width · Home/End set limits"
            on:pointerdown=move|event:web_sys::PointerEvent|{
                if event.button()!=0{return;}
                if let Some(handle)=handle.get()
                    && handle.set_pointer_capture(event.pointer_id()).is_ok()
                {
                    event.prevent_default();
                    let _=handle.focus();
                    drag.set(Some((event.client_x(),preferences.get_untracked().width)));
                }
            }
            on:pointermove=move|event:web_sys::PointerEvent|{
                if let Some((start,width))=drag.get_untracked(){
                    preferences.update(|p|p.resize(width+event.client_x()-start));
                }
            }
            on:pointerup=move|_|finish()
            on:pointercancel=move|_|finish()
            on:lostpointercapture=move|_|finish()
            on:keydown=move|event:web_sys::KeyboardEvent|{
                let width=preferences.get_untracked().width;
                let next=match event.key().as_str(){
                    "ArrowLeft"=>width-16,
                    "ArrowRight"=>width+16,
                    "Home"=>MIN_WIDTH,
                    "End"=>MAX_WIDTH,
                    _=>return,
                };
                event.prevent_default();
                preferences.update(|p|p.resize(next));
                preferences.get_untracked().save();
            }>
        </div>
    }
}
