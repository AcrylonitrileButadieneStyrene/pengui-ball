use std::sync::Arc;

use leptos::prelude::*;

use crate::states::players::player::PlayerStoreFields as _;

stylance::import_style!(pub style, "author.module.css");

#[component]
pub fn Author(uuid: Arc<str>, icon: AnyView) -> impl IntoView {
    let state = crate::state();
    let Some(author) = state
        .players
        .all
        .with_untracked(|players| players.get(&uuid).copied())
    else {
        return "(Unknown)".into_any();
    };

    let wrapper = move || {
        if *author.account().read() {
            ("[", "]")
        } else {
            ("<", ">")
        }
    };

    let badge = move || {
        author.badge().read().as_ref().map(|badge| {
            view! {
                <img
                    class=style::badge
                    src=format!("https://ynoproject.net/2kki/images/badge/{badge}.png")
                />
            }
        })
    };

    let name = move || {
        let game = &state.locations.game;
        #[allow(clippy::option_if_let_else)]
        let system = match &*author.system().read() {
            Some(system) => &*system.clone(),
            None => "default",
        };

        let uuid = uuid.clone();
        let on_contextmenu = move |event: leptos::ev::MouseEvent| {
            event.prevent_default();
            state
                .menu
                .set(Some(crate::menu::ActiveContext::UserSelected(uuid.clone())));
        };

        view! {
            <span
                on:contextmenu=on_contextmenu
                class=format!("{} theme-{game}-{system}", style::name)
                style:background-image=format!("var(--{game}-{system}-gradient)")
                style=("--shadow-color", format!("var(--{game}-{system}-shadow)"))
            >
                {author.name().get()}
            </span>
        }
    };

    view! {
        <div class=style::author>
            {icon} {move || wrapper().0} {name} {badge} {move || wrapper().1}
        </div>
    }
    .into_any()
}
