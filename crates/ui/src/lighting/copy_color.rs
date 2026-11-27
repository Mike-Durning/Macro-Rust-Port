use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{HtmlDocument, HtmlElement, HtmlTextAreaElement};

pub fn write(text: &str, feedback: RwSignal<&'static str>) {
    // Run the selected-text copy inside the original click for embedded browsers.
    let selected_copy = selected_text_copy(text);
    let Some(window) = web_sys::window() else {
        feedback.set(if selected_copy {
            "Copied"
        } else {
            "Select the value and press Ctrl+C."
        });
        return;
    };
    // Embedded browsers can keep a separate paste clipboard. Update it even when
    // selected-text copy succeeded, and start before yielding the click activation.
    let promise = window.navigator().clipboard().write_text(text);
    leptos::task::spawn_local(async move {
        let result = JsFuture::from(promise).await;
        feedback.set(if result.is_ok() || selected_copy {
            "Copied"
        } else {
            "Select the value and press Ctrl+C."
        });
    });
}

fn selected_text_copy(text: &str) -> bool {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    let Some(body) = document.body() else {
        return false;
    };
    let Ok(input) = document
        .create_element("textarea")
        .and_then(|e| e.dyn_into::<HtmlTextAreaElement>().map_err(Into::into))
    else {
        return false;
    };
    input.set_value(text);
    input.set_read_only(true);
    let _ = input.set_attribute("aria-hidden", "true");
    let _ = input.set_attribute("tabindex", "-1");
    let _ = input.set_attribute("style", "position:fixed;left:-10000px;top:0");
    let previous = document.active_element();
    if body.append_child(&input).is_err() {
        return false;
    }
    let _ = input.focus();
    input.select();
    let copied = document
        .dyn_ref::<HtmlDocument>()
        .is_some_and(|d| d.exec_command("copy").unwrap_or(false));
    input.remove();
    if let Some(previous) = previous.and_then(|e| e.dyn_into::<HtmlElement>().ok()) {
        let _ = previous.focus();
    }
    copied
}
