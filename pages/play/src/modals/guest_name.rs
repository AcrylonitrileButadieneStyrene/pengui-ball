use leptos::prelude::*;

use crate::{sidebar::session::Command, states::players::player::PlayerStoreFields as _};

stylance::import_style!(pub style, "guest_name.module.css");

#[component]
pub fn Modal() -> impl IntoView {
    view! {
        <super::Modal when=super::Modals::GuestName>
            <div>You must set a nickname before you can chat.</div>
            <div>* Maximum 10 characters</div>
            <div>* Alphanumeric characters only</div>
            <Input />
        </super::Modal>
    }
}

#[island]
fn Input() -> impl IntoView {
    let state = crate::state();
    let guest_name = state.players.local.name();

    let on_keydown = move |event: leptos::ev::KeyboardEvent| {
        if event.key() != "Enter" {
            return;
        }

        let value = event_target_value(&event);
        guest_name.set(Some(value.into()));
    };

    Effect::new(move || {
        if let Some(guest_name) = guest_name.get()
            && state.session.is_connected.get()
        {
            state
                .session
                .channel
                .send(Command::SetName(guest_name.to_string()))
                .unwrap();
        }
    });

    view! { <input class=style::input on:keydown=on_keydown /> }
}
