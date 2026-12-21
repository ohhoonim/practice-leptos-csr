use leptos::prelude::*;

use crate::components::Dashboard;

mod components;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <h2>WASM Performance</h2>
        <Dashboard />
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
