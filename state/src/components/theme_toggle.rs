use leptos::prelude::*;

use crate::model::theme::Theme;

#[component]
pub fn ThemeToggle() -> impl IntoView {
    let theme = use_context::<RwSignal<Theme>>().expect("theme context");

    Effect::new(move || leptos::logging::debug_log!("{:?}", theme.get()));

    let toggle = move |_| match theme.get() {
        Theme::Dark => theme.set(Theme::Light),
        Theme::Light => theme.set(Theme::Dark),
    };

    view! {
        <button on:click=toggle>theme toggle</button>
    }
}
