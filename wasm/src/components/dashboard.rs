use leptos::prelude::*;

// 1. #[lazy] 매크로를 사용하여 별도의 WASM 청크로 분리
#[lazy]
fn heavy_chart_calculation(data_id: usize) -> String {
    // 복잡한 연산이나 무거운 로직 처리
    format!("Chart data result for ID: {}", data_id)
}

#[component]
pub fn Dashboard() -> impl IntoView {
    let (show_chart, set_show_chart) = signal(false);

    // #[lazy] 함수를 호출하면 비동기(Async) 함수로 변환됩니다.
    let chart_resource = Resource::new(
        move || show_chart.get(),
        move |should_load| async move {
            if should_load {
                // 첫 호출 시 서버에서 해당 WASM 청크를 동적으로 로드합니다.
                Some(heavy_chart_calculation(42).await)
            } else {
                None
            }
        },
    );

    view! {
        <div>
            <button on:click=move |_| set_show_chart.set(true)>"Load Chart"</button>
            <Suspense fallback=|| view! { <p>"Loading chart chunk..."</p> }>
                {move || {
                    chart_resource.get().map(|result| {
                        view! { <p>{result.unwrap_or_default()}</p> }
                    })
                }}
            </Suspense>
        </div>
    }
}
