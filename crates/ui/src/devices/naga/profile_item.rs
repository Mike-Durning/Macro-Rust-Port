use super::state::MouseModel;
use leptos::prelude::*;

#[component]
pub(super) fn MouseProfileItem(id: String) -> impl IntoView {
    let m = expect_context::<MouseModel>();
    let id = StoredValue::new(id);
    let name = Signal::derive(move || {
        m.profiles.with(|profiles| {
            profiles
                .iter()
                .find(|p| p.id == id.get_value())
                .map(|p| p.name.clone())
                .unwrap_or_default()
        })
    });
    let renaming = RwSignal::new(false);
    let edited = RwSignal::new(String::new());
    let error = move || m.name_error(&id.get_value(), &edited.get());
    view! {
        <div class="profile-item" class:selected=move||m.profile_id.get()==id.get_value()>
            <Show when=move||!renaming.get()>
                <button type="button" class="profile-select" disabled=move||m.busy.get()||!m.ready()
                    on:click=move|_|{
                        if let Some(profile)=m.profiles.with_untracked(|p|p.iter().find(|p|p.id==id.get_value()).cloned()){
                            m.select_profile(profile);
                        }
                    }>
                    <span class="profile-icon">"▦"</span>
                    <span class="profile-label"><strong>{move||name.get()}</strong>
                        <small>{move||if m.profile_id.get()==id.get_value(){"Current profile"}else{"Saved on this PC"}}</small>
                    </span>
                </button>
                <div class="profile-row-actions">
                    <button type="button" class="profile-row-action profile-rename-button" title="Rename profile"
                        aria-label=move||format!("Rename mouse profile {}",name.get()) disabled=move||m.busy.get()
                        on:click=move|_|{edited.set(name.get_untracked());renaming.set(true);}>"✎"</button>
                    <button type="button" class="profile-row-action profile-delete-button" title="Delete profile"
                        aria-label=move||format!("Delete mouse profile {}",name.get()) disabled=move||m.busy.get()
                        on:click=move|_|m.delete_profile(id.get_value())>"×"</button>
                </div>
            </Show>
            <Show when=move||renaming.get()>
                <form class="profile-rename-form" aria-label="Rename mouse profile"
                    on:submit=move|ev|{
                        ev.prevent_default();
                        if error().is_none()&&!m.busy.get_untracked(){
                            m.rename_profile(id.get_value(),edited.get_untracked());renaming.set(false);
                        }
                    }>
                    <input type="text" aria-label="New mouse profile name" maxlength="80"
                        prop:value=move||edited.get() aria-invalid=move||error().is_some()
                        disabled=move||m.busy.get() on:input=move|ev|edited.set(event_target_value(&ev))
                        on:keydown=move|ev|{if ev.key()=="Escape"{ev.prevent_default();renaming.set(false);}}/>
                    <small class="profile-rename-error" role="status">{move||error().unwrap_or_default()}</small>
                    <div class="profile-rename-actions">
                        <button type="submit" class="button" disabled=move||m.busy.get()||error().is_some()>"Save"</button>
                        <button type="button" class="button subtle" on:click=move|_|renaming.set(false)>"Cancel"</button>
                    </div>
                </form>
            </Show>
        </div>
    }
}
