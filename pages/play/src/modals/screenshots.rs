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

    view! {
        <div
            class=style::screenshot
            class=("pop-out", true)
            style=("--ui-theme-border-url", border)
        >
            <img src=image loading="lazy" crossorigin />
            <div class=style::options style=("background-image", background)>
                <button class=style::public class=("pop-out", true) class=("enabled", public)>
                    <svg viewBox="0 0 18 18">
                        <path d="m9 0a1 1 0 0 0 0 18 1 1 0 0 0 0-18v18q-10-9 0-18 10 9 0 18m-7.5-4q7.5-3 15 0m-15-10q7.5 2 15 0m-16.5 5h18" />
                    </svg>
                </button>
                <Show when=public fallback=|| ()>
                    <button class="pop-out">
                        <svg viewBox="0 0 18 18"><path d="m16.65 2c-1.875-2.025-4.875-1.95-6.825 0.075l-0.825 0.975-0.825-0.975c-1.95-2.025-4.95-2.1-6.75-0.075h-0.075c-1.8 1.95-1.8 5.25 0.15 7.275l4.05 4.425 3.45 3.675 3.3-3.6 4.2-4.5c1.95-2.025 1.95-5.325 0.15-7.275z"></path></svg>
                    </button>
                    <div>C</div>
                    <button class="pop-out">
                        <svg viewBox="0 0 18 18"><path d="m0 9c2-3 6-5 9-5s7 1 9 5m-18 0c2 3 6 5 9 5s7-1 9-5m-9-3a1 1 0 0 0 0 6 1 1 0 0 0 0 -6"></path><path d="m-2 16l22-14"></path></svg>
                    </button>
                </Show>
                <button class="pop-out">
                    <svg viewBox="0 0 18 18"><path d="m3.5 2h11q2 0 2 3h-15q0-3 2-3m4-2h2q2 0 2 2h-5q0-2 2-2m-5.5 5 1 13h10l1-13m-8.5 11-0.5-9m3 9v-9m2.5 9 0.5-9"></path></svg>
                </button>
            </div>
            <locations::Location location />
        </div>
    }
}
