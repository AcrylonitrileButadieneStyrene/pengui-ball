use std::sync::Arc;

use leptos::prelude::*;

pub mod screenshots;
pub mod user;

pub struct State {
    pub user: LocalResource<Result<user::User, user::UserError>>,
    pub user_screenshots: LocalResource<Vec<Arc<screenshots::Screenshot>>>,
    pub has_account: Signal<bool>,
}

impl State {
    pub fn new(game: &str) -> Self {
        let user = user::resource(game);

        Self {
            user,
            user_screenshots: screenshots::resource(),
            has_account: Signal::derive(move || {
                user.read()
                    .as_ref()
                    .is_some_and(|user| user.as_ref().is_ok_and(|user| user.registered))
            }),
        }
    }
}
