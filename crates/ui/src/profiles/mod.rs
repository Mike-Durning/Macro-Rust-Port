mod list_item;
mod status_notice;
mod transfer;
use crate::state::{Model, post};
use leptos::prelude::*;
use macro_core::model::AppState;

#[component]
pub fn Profiles() -> impl IntoView {
    let m = expect_context::<Model>();
    view! {
        <section class="profiles-panel" aria-label="Profiles"><div class="sidebar-top">
            <p class="eyebrow">"PROFILES"</p>
            <button class="button profile-new-button" aria-label="New profile" title="New profile"
                disabled=move||m.busy.get() on:click=move|_|m.new_profile()>
                <span aria-hidden="true">"＋"</span>"New"
            </button>
            <status_notice::StatusNotice/>
        </div>
            <div class="profile-list"><For each=move||m.server.with(|s|s.profiles.clone()) key=|p|p.id.clone() children=move|profile|{
                view!{<list_item::ProfileListItem profile/>}
            }/></div>
            <div class="profile-details"><label>"Profile name"<input type="text" aria-label="Profile name" maxlength="80" disabled=move||m.editing_disabled()
                aria-invalid=move||m.profile_name_error().is_some() aria-describedby="profile-name-feedback"
                prop:value=move||m.draft.with(|p|p.name.clone()) on:input=move|e|{let name=event_target_value(&e);m.edit(|p|p.name=name);}/></label>
                <small id="profile-name-feedback" class="profile-name-feedback" class:invalid=move||m.profile_name_error().is_some() aria-live="polite">
                    {move||m.profile_name_error().unwrap_or("Names must be unique, ignoring case.".into())}
                </small>
                <Show when=move||m.server.with(|s|s.snapshot.is_none())>
                    <button class="button full save-profile" disabled=move||m.busy.get()||!m.dirty.get()||m.profile_name_error().is_some() on:click=move|_|m.save()>"Save profile"</button>
                </Show>
                <div class="profile-transfer"><button class="button subtle" disabled=move||m.busy.get() on:click=move|_|transfer::export(m)>"↓ Export"</button>
                    <button class="button subtle" disabled=move||m.busy.get() on:click=move|_|transfer::import(m)>"↑ Import"</button></div>
                <button class="delete-profile" disabled=move||m.busy.get()||m.draft.with(|p|p.id.is_empty())
                    on:click=move|_|m.delete_profile(m.draft.get_untracked().id)>"Delete profile"</button>
            </div><Show when=move||m.server.with(|s|s.runtime.enabled_macros>0)><div class="runtime-status"><p>{move||m.server.with(|s|format!("{} macros ready · {} runs",s.runtime.enabled_macros,s.runtime.completed))}</p>
                    <button class="button full" on:click=move|_|m.task(async move{let _:AppState=post("/api/cancel",&()).await?;Ok("Macro cancelled.".into())})>"Stop running macro"</button>
                    <p class="runtime-error">{move||m.server.with(|s|s.runtime.last_error.clone().unwrap_or_default())}</p></div></Show>
        </section>
    }
}
