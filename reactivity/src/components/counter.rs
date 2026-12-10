
use leptos::{ev::reset, prelude::*};

#[component]
pub fn Counter() -> impl IntoView {
    let (count, set_count) = signal(0);

    let add_two_count = move |_| set_count.update(|n| *n += 2);

    // let double_count =  move || count.get() * 2; 
    let double_count =  Memo::new(move |_| count.get() * 2); 
    let reset_count = move |_| set_count.set(0);

    Effect::new(move |_| {
        leptos::logging::log!("{}", count.read());
    });

    view! {
        <h1>{count}</h1>
        <h1>{double_count}</h1>
        <button on:click=move |_| set_count.update(|n| *n += 1)>1씩 증가</button>
        <button on:click=add_two_count>2씩 증가</button>
        <button on:click=reset_count>Reset</button>
    }
}