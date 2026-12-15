use leptos::prelude::*;

use crate::components::PostList;

mod components;
mod model;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <h1>Leptos CSR: Async and Resource</h1>
        <PostList /> 
    }
}