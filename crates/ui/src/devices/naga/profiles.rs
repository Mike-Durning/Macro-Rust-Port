use super::{profile_item::MouseProfileItem, state::MouseModel};
use leptos::prelude::*;

#[component]
pub fn MouseProfiles() -> impl IntoView {
    let m = expect_context::<MouseModel>();
    view! {
        <section class="profiles-panel" aria-label="Mouse profiles">
            <div class="sidebar-top">
                <p class="eyebrow">"PROFILES"</p>
                <button type="button" class="button profile-new-button" aria-label="New mouse profile"
                    disabled=move||!m.ready()||m.busy.get() on:click=move|_|m.new_profile()>
                    <span aria-hidden="true">"＋"</span>"New"
                </button>
                <div class="notice profile-status" class:error=move||m.error.get() aria-hidden="true">
                    {move||if m.error.get(){"Error"}else if m.busy.get(){"Saving"}else if !m.ready(){"Offline"}else{"Ready"}}
                </div>
                <p class="profile-status-detail" class:error=move||m.error.get() role="status" aria-live="polite">
                    {move||{let message=m.message.get();if message=="Ready"{String::new()}else{message}}}
                </p>
            </div>
            <div class="profile-list"><For each=move||m.profiles.get() key=|p|p.id.clone()
                children=move|profile|view!{<MouseProfileItem id=profile.id/>}/></div>
            <div class="profile-details">
                <label>"Profile name"<input type="text" aria-label="Mouse profile name" maxlength="80"
                    prop:value=move||m.profile_name.get() disabled=move||!m.ready()||m.busy.get()
                    aria-invalid=move||m.profile_name_error().is_some() aria-describedby="mouse-profile-name-feedback"
                    on:input=move|ev|m.profile_name.set(event_target_value(&ev))
                    on:blur=move|ev|{
                        m.profile_name.set(event_target_value(&ev));
                        if m.profile_name_error().is_none(){m.save_profile_name();}
                    }
                    on:keydown=move|ev|{if ev.key()=="Enter"{let _=event_target::<web_sys::HtmlInputElement>(&ev).blur();}}/>
                </label>
                <Show when=move||m.profile_name_error().is_some()>
                    <small id="mouse-profile-name-feedback" class="profile-name-feedback invalid" role="status">
                        {move||m.profile_name_error().unwrap_or_default()}
                    </small>
                </Show>
            </div>
        </section>
    }
}
