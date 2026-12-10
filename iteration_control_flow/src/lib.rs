
use leptos::prelude::*;

use crate::{components::LoginGate, pages::TodoPage};

mod components;
mod pages;
mod model;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <TodoPage />
        <hr />
        <LoginGate />
    }
}