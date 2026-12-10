
use leptos::prelude::*;

use crate::components::{Counter, WordCounter};

mod components;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Counter />
        <hr />
        <WordCounter />
    }
}