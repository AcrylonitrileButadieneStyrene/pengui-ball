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
                <div></div>
                <div></div>
                <div></div>
            </div>
            <locations::Location location />
        </div>
    }
}
