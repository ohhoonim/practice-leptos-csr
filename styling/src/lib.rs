use leptos::prelude::*;

use crate::components::{MotionCard, Tabbar};

mod components;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <main>
            <Tabbar />
            <MotionCard />
        </main>
    }
}
