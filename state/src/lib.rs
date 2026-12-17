use leptos::prelude::*;

use crate::{
    components::{CartSummary, ThemeToggle},
    model::theme::Theme,
};

mod components;
mod model;

#[component]
pub fn App() -> impl IntoView {
    let theme = RwSignal::new(Theme::Light);
    provide_context(theme);

    let current_theme = move || {
        let mut classes = vec!["app"];

        classes.push(match theme.get() {
            Theme::Dark => "light",
            Theme::Light => "dark",
        });
        classes.join(" ")
    };

    view! {
        <div class=current_theme>
            <h1>State Management</h1>
            <hr />
            <ThemeToggle />
            <hr />
            <CartSummary />
        </div>
    }
}
