use leptos::prelude::*;

use crate::components::{MultiStep, Preferences};

mod components;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <h1>Leptos CSR: Form and Event</h1>
        <Preferences />
        <MultiStep />
    }
}
