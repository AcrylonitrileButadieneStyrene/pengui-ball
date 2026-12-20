use leptos::prelude::*;

#[component]
pub fn Svgs() -> impl IntoView {
    view! {
        <svg style:display="none">
            <defs>
                <path
                    id="screenshotGlobe"
                    d="m9 0a1 1 0 0 0 0 18 1 1 0 0 0 0-18v18q-10-9 0-18 10 9 0 18m-7.5-4q7.5-3 15 0m-15-10q7.5 2 15 0m-16.5 5h18"
                />
                <path
                    id="screenshotHeart"
                    d="m16.65 2c-1.875-2.025-4.875-1.95-6.825 0.075l-0.825 0.975-0.825-0.975c-1.95-2.025-4.95-2.1-6.75-0.075h-0.075c-1.8 1.95-1.8 5.25 0.15 7.275l4.05 4.425 3.45 3.675 3.3-3.6 4.2-4.5c1.95-2.025 1.95-5.325 0.15-7.275z"
                />
                <path
                    id="screenshotEye"
                    d="m0 9c2-3 6-5 9-5s7 1 9 5m-18 0c2 3 6 5 9 5s7-1 9-5m-9-3a1 1 0 0 0 0 6 1 1 0 0 0 0 -6"
                />
                <path id="screenshotEyeSlash" d="m-2 16l22-14" />
                <path
                    id="screenshotTrash"
                    d="m3.5 2h11q2 0 2 3h-15q0-3 2-3m4-2h2q2 0 2 2h-5q0-2 2-2m-5.5 5 1 13h10l1-13m-8.5 11-0.5-9m3 9v-9m2.5 9 0.5-9"
                />
            </defs>
        </svg>
    }
}
