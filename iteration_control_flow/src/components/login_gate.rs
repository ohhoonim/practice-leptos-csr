use leptos::prelude::*;

#[component]
pub fn LoginGate() -> impl IntoView {
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let logged_in = RwSignal::new(false);

    Effect::new(move |_| {
        leptos::logging::log!("{}, {}, {}", 
            email.read(), password.read(), logged_in.read());
    });

    view! {
        <h1>Lgoin Gate</h1>
        // 아래 내용을 <Show />로 변경해보기 
        {move || {
            if !logged_in.get() {
                view! {
                    <form class="stack" on:submit=move |event| {
                        event.prevent_default();
                        if email.read().contains('@') && password.read().len() >= 4 {
                            logged_in.set(true);
                        }
                    }>
                        <input
                            type="email"
                            placeholder="email"
                            prop:value=email
                            on:input:target=move |event| email.set(event.target().value())
                        />
                        <input
                            type="password"
                            placeholder="password"
                            bind:value=password
                        />
                        <button type="submit">"Log in"</button>
                    </form>
                    }.into_any()
                } else {
                    view!{
                        <div class="success">
                            <strong>"Welcome back."</strong>
                            <p>{move || format!("Signed in as {}", email.get())}</p>
                            <button on:click=move |_| logged_in.set(false)>"Log out"</button>
                        </div>
                    }.into_any()
                }
            }}

        }
    }
