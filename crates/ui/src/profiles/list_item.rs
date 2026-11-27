use crate::state::Model;
use leptos::prelude::*;
use macro_core::model::{ProfileSummary, RenameProfileRequest};

#[component]
pub fn ProfileListItem(profile: ProfileSummary) -> impl IntoView {
    let m = expect_context::<Model>();
    let id = StoredValue::new(profile.id);
    let feedback_id = StoredValue::new(format!("rename-error-{}", id.get_value()));
    let name = Signal::derive(move || {
        m.server.with(|s| {
            s.profiles
                .iter()
                .find(|p| p.id == id.get_value())
                .map(|p| p.name.clone())
                .unwrap_or_default()
        })
    });
    let renaming = RwSignal::new(false);
    let edited_name = RwSignal::new(String::new());
    let error = Signal::derive(move || m.rename_profile_error(&id.get_value(), &edited_name.get()));
    let input = NodeRef::<leptos::html::Input>::new();
    Effect::new(move || {
        if renaming.get()
            && let Some(input) = input.get()
        {
            let _ = input.focus();
            input.select();
        }
    });

    view! {
        <div class="profile-item" class:selected=move||m.draft.with(|p|p.id==id.get_value())>
            <Show when=move||!renaming.get()>
                <button class="profile-select" disabled=move||m.busy.get()
                    on:click=move|_|m.select_profile(id.get_value())>
                    <span class="profile-icon">"▦"</span>
                    <span class="profile-label"><strong>{move||name.get()}</strong>
                        <small>{move||if m.server.with(|s|s.active_profile.as_ref()==Some(&id.get_value())){
                            "Applied to board"
                        }else{"Saved on this PC"}}</small>
                    </span>
                </button>
                <div class="profile-row-actions">
                    <button type="button" class="profile-row-action profile-rename-button" title="Rename profile"
                        aria-label=move||format!("Rename {}",name.get()) disabled=move||m.busy.get()
                        on:click=move|_|{edited_name.set(name.get_untracked());renaming.set(true);}>
                        <svg viewBox="0 0 24 24" aria-hidden="true" width="15" height="15">
                            <path d="m16 3 5 5-12 12-6 1 1-6Z M14 5l5 5"/>
                        </svg>
                    </button>
                    <button type="button" class="profile-row-action profile-delete-button"
                        aria-label=move||format!("Delete {}",name.get())
                        title="Delete profile"
                        disabled=move||m.busy.get()
                        on:click=move|_|m.delete_profile(id.get_value())>
                        <svg viewBox="0 0 24 24" aria-hidden="true" width="15" height="15">
                            <path d="M3 6h18 M9 6V3h6v3 M6 6l1 15h10l1-15 M10 10v7 M14 10v7"/>
                        </svg>
                    </button>
                </div>
            </Show>
            <Show when=move||renaming.get()>
                <form class="profile-rename-form" aria-label=move||format!("Rename {}",name.get())
                    on:submit=move|event|{
                        event.prevent_default();
                        if m.busy.get_untracked() || error.get_untracked().is_some(){return;}
                        let request=RenameProfileRequest{id:id.get_value(),name:edited_name.get_untracked()};
                        m.task(async move{
                            m.rename_profile(request).await?;
                            renaming.set(false);
                            Ok("Profile renamed.".into())
                        });
                    }>
                    <input node_ref=input type="text" aria-label="New profile name" maxlength="80"
                        aria-invalid=move||error.get().is_some() aria-describedby=move||feedback_id.get_value()
                        prop:value=move||edited_name.get() disabled=move||m.busy.get()
                        on:input=move|event|edited_name.set(event_target_value(&event))
                        on:keydown=move|event|{if event.key()=="Escape"{event.prevent_default();renaming.set(false);}}/>
                    <Show when=move||error.get().is_some()>
                        <small id=move||feedback_id.get_value() class="profile-rename-error" role="status">
                            {move||error.get().unwrap_or_default()}
                        </small>
                    </Show>
                    <div class="profile-rename-actions">
                        <button class="button" type="submit" disabled=move||m.busy.get()||error.get().is_some()>"Save"</button>
                        <button class="button subtle" type="button" disabled=move||m.busy.get()
                            on:click=move|_|renaming.set(false)>"Cancel"</button>
                    </div>
                </form>
            </Show>
        </div>
    }
}
