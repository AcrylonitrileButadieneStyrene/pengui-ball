use std::sync::Arc;

use leptos::prelude::*;
use wasm_bindgen::JsCast;

#[derive(Clone, Debug)]
pub enum ActiveContext {
    UserSelected(Arc<str>),
}

stylance::import_style!(style, "menu.module.css");

#[island]
pub fn ContextMenu() -> impl IntoView {
    let state = crate::state();
    let mouse = leptos_use_mouse::use_mouse();

    let node_ref = NodeRef::new();

    let on_focusout = |event: leptos::ev::FocusEvent| {
        let this = event_target::<leptos::web_sys::Node>(&event);
        let next = event.related_target().and_then(|val| val.dyn_into().ok());
        if !this.contains(next.as_ref()) {
            state.menu.set(None);
        }
    };

    move || {
        state.menu.get().map(move |context| {
            let x = mouse.x.get_untracked();
            let y = mouse.y.get_untracked();
            let as_px = |val: f64| format!("{val}px");

            // sometimes autofocus does not work, likely due to the element only
            // moving and not being destroyed and created by leptos
            node_ref.on_load(|node: leptos::web_sys::HtmlDivElement| node.focus().unwrap());

            view! {
                <div
                    class=style::menu
                    style:left=as_px(x)
                    style:top=as_px(y)
                    on:focusout=on_focusout
                    tabindex="-1"
                    autofocus
                    node_ref=node_ref
                >
                    <RenderContext context state />
                </div>
            }
        })
    }
}

#[component]
fn RenderContext(context: ActiveContext, state: &'static crate::state::PlayState) -> impl IntoView {
    let copy_to_clipboard = Action::new_local(|uuid: &Arc<str>| {
        let uuid = uuid.clone();
        async move {
            let res = window().navigator().clipboard().write_text(&uuid).await;
            if let Err(err) = res {
                let message =
                    format!("Failed to copy to clipboard.\nText to copy: {uuid}\n\nError: {err:?}");
                window().alert_with_message(&message).unwrap();
            }
        }
    });

    match context {
        ActiveContext::UserSelected(uuid) => {
            let on_click_copy_uuid = {
                let uuid = uuid.clone();
                move |_| drop(copy_to_clipboard.dispatch(uuid.clone()))
            };

            let on_click_moderate = {
                let value = Some(crate::modals::Modals::Moderation);
                move |_| {
                    state.modal.set(value);
                    state.moderation_selected.set(Some(uuid.clone()));
                }
            };

            view! {
                <button>Add Friend</button>
                <button>Mention</button>
                <button on:click=on_click_copy_uuid>Copy UUID</button>
                <button on:click=on_click_moderate>Moderate</button>
            }
            .into_any()
        }
    }
}
