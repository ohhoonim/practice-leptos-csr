use leptos::prelude::*;

use crate::components::slice_drawer::SlideDrawer;

mod components;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <h2>Anaimation</h2>
        <SlideDrawer />
    }
}
