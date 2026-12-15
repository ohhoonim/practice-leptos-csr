use leptos::prelude::*;

use crate::model::{fetch_maybe_bad, fetch_posts};

#[component]
pub fn PostList() -> impl IntoView {

    let posts = LocalResource::new(fetch_posts);

    view! {
        <Suspense fallback=Skeleton>
            {move || {
                posts
                    .get()
                    .map(|result| match result {
                        Ok(post_list) => {
                            view! {
                                <div>
                                    {post_list
                                        .into_iter()
                                        .map(|post| {
                                            view! {
                                                <article>
                                                    <strong>{format!("Post {}", post.id)}</strong>
                                                    <h3>{post.title}</h3>
                                                    <p>{post.body}</p>
                                                </article>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }
                                .into_any()
                        }
                        Err(error) => view! { <p class="error">{error}</p> }.into_any(),
                    })
            }}
        </Suspense>
    }
}

    
#[component]
pub fn Skeleton() -> impl IntoView {
    view! { <h1>Loading...</h1> }
}