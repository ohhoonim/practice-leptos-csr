
use leptos::prelude::*;

use crate::model::Todo;

#[component]
pub fn TodoForm(
    add_handle: Callback<Todo>
) -> impl IntoView {

    let new_todo = Todo {
        id: 3,
        title: String::from("새로운 일"),
    };
    view! {
        <input type="text" />
        <button on:click=move |_| add_handle.run(new_todo.clone())>등록</button>
    }
}