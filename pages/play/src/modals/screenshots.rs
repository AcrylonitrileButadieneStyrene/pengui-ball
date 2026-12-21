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

    let delete = {
        let id = screenshot.id.clone();
        move |_event| {
            if window()
                .confirm_with_message("Are you sure you want to delete this screenshot?")
                .unwrap_or_default()
            {
                delete(id.clone());
            }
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
                    <input type="checkbox" checked=public on:input=toggle_public />
                    <svg viewBox="0 0 18 18">
                        <use href="#screenshotGlobe" />
                    </svg>
                </label>
                <Show when=public fallback=|| ()>
                    <label class=style::liked class=("pop-out", true)>
                        <input type="checkbox" checked=liked on:input=toggle_liked />
                        <svg viewBox="0 0 18 18">
                            <use href="#screenshotHeart" />
                        </svg>
                    </label>
                    <div>{likes}</div>
                    <label class=style::spoiler class=("pop-out", true)>
                        <input type="checkbox" checked=spoiler on:input=toggle_spoiler />
                        <svg viewBox="0 0 18 18">
                            <use href="#screenshotEye" />
                            <use href="#screenshotEyeSlash" />
                        </svg>
                    </label>
                </Show>
                <button class="pop-out" on:click=delete>
                    <svg viewBox="0 0 18 18">
                        <use href="#screenshotTrash" />
                    </svg>
                </button>
            </div>
            <locations::Location location />
        </div>
    }
}

fn delete(id: Arc<str>) {
    leptos::task::spawn_local(async move {
        if let Err(err) = gloo_net::http::Request::delete(&format!(
            "https://api.ynoproject.net/secure/screenshots/{id}"
        ))
        .credentials(leptos::web_sys::RequestCredentials::Include)
        .send()
        .await
        {
            window()
                .alert_with_message(&format!("error while deleting screenshot: {err}"))
                .unwrap();
        }
    });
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
