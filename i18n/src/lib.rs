use leptos::prelude::*;

use crate::{
    components::{GreetingCard, LanguageSwitcher},
    models::{initial_language, t},
};

mod components;
mod models;

#[component]
pub fn App() -> impl IntoView {
    let lang = RwSignal::new(initial_language());
    provide_context(lang);

    Effect::new(move |_| {
        let current = lang.get();
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("lang", current.code());
            let _ = root.set_attribute("dir", current.dir());
        }
        document().set_title(t(current, "title"));
    });

    view! {
        <h2>Leptos CSR: i18n and Accessibility</h2>
        <LanguageSwitcher />

        <GreetingCard />
    }
}
