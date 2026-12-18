use leptos::prelude::*;

use crate::components::todo::{Todo, Todos};

mod components;

#[component]
pub fn TodoApp() -> impl IntoView {
    let (todos, _) = signal(Todos::new(vec![
        Todo {
            title: "Rust 공부".into(),
            completed: false,
        },
        Todo {
            title: "Leptos 공부".into(),
            completed: true,
        },
    ]));

    // 비즈니스 로직이 클로저 안에 존재
    let num_remaining = move || todos.read().num_remaining();

    view! {
        <div>
            <h2>"Todo List"</h2>
            <p>"남은 할 일: " {num_remaining}</p>
            {move || todos.read().items.iter().map(|item| {
                view! {
                    <p>{item.title.clone()} - {item.completed}</p>
                }
            }).collect_view()}
        </div>
    }
}
