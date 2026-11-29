use std::sync::Arc;

use leptos::prelude::*;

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
    let on_blur = |_| state.menu.set(None);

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
                    on:blur=on_blur
                    tabindex="-1"
                    autofocus
                    node_ref=node_ref
                >
                    <RenderContext context />
                </div>
            }
        })
    }
}

#[component]
fn RenderContext(context: ActiveContext) -> impl IntoView {
    match context {
        ActiveContext::UserSelected(_uuid) => view! {
            <button>Add Friend</button>
            <button>Mention</button>
        }
        .into_any(),
    }
}
