use leptos::prelude::*;

use crate::model::Todo;

#[component]
pub fn TodoList(
    todos: RwSignal<Vec<Todo>>
) -> impl IntoView {

    view! {
        <h1>할 일</h1>
        <ul>
            // 리스트 부분을 <For /> 로 변경해보기
            {move || {
                todos
                    .get()
                    .iter()
                    .map(|todo| {
                        view! { <li>{format!("{} {}", todo.id, todo.title)}</li> }
                    })
                    .collect_view()
            }}
        </ul>
    }
}

// .get()을 사용하면 복제가 일어나므로, with 사용  
//
// {move || {
//     todos.with(|todos| {
//         todos.iter()
//             .map(|todo| {
//                 view! {
//                     <li>
//                         {format!("{} {}", todo.id, todo.title)}
//                     </li>
//                 }
//             })
//             .collect_view()
//     })
// }}