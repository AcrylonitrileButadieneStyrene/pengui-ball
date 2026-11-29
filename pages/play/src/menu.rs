use std::sync::Arc;

use leptos::prelude::*;

#[derive(Debug)]
pub enum ActiveContext {
    UserSelected(Arc<str>),
}

stylance::import_style!(style, "menu.module.css");

#[island]
pub fn ContextMenu() -> impl IntoView {
    let state = crate::state();
    let mouse = leptos_use_mouse::use_mouse();

    move || {
        state.menu.read().as_ref().map(move |context| {
            let x = mouse.x.get_untracked();
            let y = mouse.y.get_untracked();
            let as_px = |val: f64| format!("{val}px");

            view! {
                <div class=style::menu style:left=as_px(x) style:top=as_px(y)>
                </div>
            }
        })
    }
}
