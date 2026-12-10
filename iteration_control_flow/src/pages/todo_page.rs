use leptos::prelude::*;

use crate::components::{TodoForm, TodoList};
use crate::model::Todo;

#[component]
pub fn TodoPage() -> impl IntoView {
    let todos = RwSignal::new(Todo::initTodos());

    let add_handle = Callback::new(move |todo: Todo| todos.update(|items| items.push(todo)));

    view! {
        <span>this is todo page</span>

        <TodoForm add_handle />
        <TodoList todos />
    }
}
