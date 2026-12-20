use std::sync::Arc;

use leptos::prelude::*;

use crate::state::api::screenshots::Screenshot;

stylance::import_style!(pub style, "screenshots.module.css");

#[component]
pub fn Modal() -> impl IntoView {
    view! {
        <super::Modal when=super::Modals::Screenshots>
            <div>My Screenshots</div>
            <Screenshots />
        </super::Modal>
    }
}

#[island]
fn Screenshots() -> impl IntoView {
    let state = crate::state();
    let screenshots = state.api.user_screenshots;

    let mut opened = false;
    Effect::new(move || {
        let was_opened = opened;
        opened = state.modal.get() == Some(super::Modals::Screenshots);
        if opened && !was_opened {
            screenshots.refetch();
        }
    });

    let each = move || screenshots.get().unwrap_or_default();
    let key = |item: &Arc<Screenshot>| Arc::as_ptr(item);

    view! {
        <Transition fallback=|| ()>
            <div class=style::container>
                <For each=each key=key let(screenshot)>
                    <Screenshot screenshot />
                </For>
            </div>
        </Transition>
    }
}

#[component]
fn Screenshot(screenshot: Arc<Screenshot>) -> impl IntoView {
    let (public, set_public) = signal(screenshot.public);
    let (spoiler, set_spoiler) = signal(screenshot.spoiler);
    let (likes, set_likes) = signal(screenshot.likes);
    let (liked, set_liked) = signal(screenshot.liked);
    leptos::logging::log!("liked is {}", liked.get_untracked());

    let location = locations::Location {
        game: screenshot.game.clone(),
        map: screenshot.map.parse().unwrap(),
        x: screenshot.map_x,
        y: screenshot.map_y,
        previous: None,
    };

    let image = format!(
        "https://ugc.ynoproject.net/screenshots/{}/{}.png",
        screenshot.uuid, screenshot.id,
    );
    let border = format!(
        "url('_yno/images/ui/{}/{}/border.png')",
        screenshot.game, screenshot.system,
    );
    let background = format!(
        "url('_yno/images/ui/{}/{}/containerbg.png')",
        screenshot.game, screenshot.system,
    );

    let toggle_public = move |_event| set_public.update(|value| *value ^= true);
    let toggle_spoiler = move |_event| set_spoiler.update(|value| *value ^= true);
    let toggle_liked = move |_event| {
        let liked = liked.get_untracked();
        set_liked(!liked);
        set_likes(likes.get_untracked() + u16::from(!liked) * 2 - 1);
    };

    let delete = move |_event| {
        if window()
            .confirm_with_message("Are you sure you want to delete this screenshot?")
            .unwrap_or_default()
        {
            leptos::logging::log!("deleting screenshot");
        }
    };

    Effect::new({
        let mut init = true;
        let id = screenshot.id.clone();
        move || {
            let public = public();
            let spoiler = spoiler();

            if !init {
                patch(id.clone(), public, spoiler);
            }

            init = false;
        }
    });

    Effect::new({
        let mut init = true;
        move || {
            let liked = liked();

            if !init {
                like(screenshot.id.clone(), liked);
            }

            init = false;
        }
    });

    view! {
        <div
            class=style::screenshot
            class=("pop-out", true)
            style=("--ui-theme-border-url", border)
        >
            <img src=image loading="lazy" crossorigin />
            <div class=style::options style=("background-image", background)>
                <label class=style::public class=("pop-out", true)>
                    <input
                        type="checkbox"
                        checked=public
                        on:input=toggle_public
                    />
                    <svg viewBox="0 0 18 18">
                        <path d="m9 0a1 1 0 0 0 0 18 1 1 0 0 0 0-18v18q-10-9 0-18 10 9 0 18m-7.5-4q7.5-3 15 0m-15-10q7.5 2 15 0m-16.5 5h18" />
                    </svg>
                </label>
                <Show when=public fallback=|| ()>
                    <label class=style::liked>
                        <input
                            type="checkbox"
                            checked=liked
                            on:input=toggle_liked
                        />
                        <svg viewBox="0 0 18 18">
                            <path d="m16.65 2c-1.875-2.025-4.875-1.95-6.825 0.075l-0.825 0.975-0.825-0.975c-1.95-2.025-4.95-2.1-6.75-0.075h-0.075c-1.8 1.95-1.8 5.25 0.15 7.275l4.05 4.425 3.45 3.675 3.3-3.6 4.2-4.5c1.95-2.025 1.95-5.325 0.15-7.275z"></path>
                        </svg>
                    </label>
                    <div>{likes}</div>
                    <label class=style::spoiler>
                        <input
                            type="checkbox"
                            checked=spoiler
                            on:input=toggle_spoiler
                        />
                        <svg viewBox="0 0 18 18">
                            <path d="m0 9c2-3 6-5 9-5s7 1 9 5m-18 0c2 3 6 5 9 5s7-1 9-5m-9-3a1 1 0 0 0 0 6 1 1 0 0 0 0 -6"></path>
                            <path d="m-2 16l22-14"></path>
                        </svg>
                    </label>
                </Show>
                <button class="pop-out" on:click=delete>
                    <svg viewBox="0 0 18 18">
                        <path d="m3.5 2h11q2 0 2 3h-15q0-3 2-3m4-2h2q2 0 2 2h-5q0-2 2-2m-5.5 5 1 13h10l1-13m-8.5 11-0.5-9m3 9v-9m2.5 9 0.5-9"></path>
                    </svg>
                </button>
            </div>
            <locations::Location location />
        </div>
    }
}

fn patch(id: Arc<str>, public: bool, spoiler: bool) {
    leptos::task::spawn_local(async move {
        if let Err(err) = gloo_net::http::Request::patch(&format!(
            "https://api.ynoproject.net/secure/screenshots/{id}?public={public}&spoiler={spoiler}"
        ))
        .credentials(leptos::web_sys::RequestCredentials::Include)
        .send()
        .await
        {
            window()
                .alert_with_message(&format!("error while patching screenshot: {err}"))
                .unwrap();
        }
    });
}

fn like(id: Arc<str>, liked: bool) {
    leptos::task::spawn_local(async move {
        if let Err(err) = gloo_net::http::RequestBuilder::new(&format!(
            "https://api.ynoproject.net/secure/screenshots/{id}/likes"
        ))
        .method(if liked {
            gloo_net::http::Method::PUT
        } else {
            gloo_net::http::Method::DELETE
        })
        .credentials(leptos::web_sys::RequestCredentials::Include)
        .send()
        .await
        {
            window()
                .alert_with_message(&format!("error while setting screenshot like: {err}"))
                .unwrap();
        }
    });
}
