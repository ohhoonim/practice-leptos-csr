use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Tokens,
    Components,
    Layout,
}

#[component]
pub fn Tabbar() -> impl IntoView {
    let active = RwSignal::new(Tab::Tokens);

    view! {
        <section class="panel">
            <h2>"class:active"</h2>
            <div class="tabs">
                <button
                    class:active=move || active.get() == Tab::Tokens
                    on:click=move |_| active.set(Tab::Tokens)
                >"Tokens"</button>
                <button
                    class:active=move || active.get() == Tab::Components
                        on:click=move |_| active.set(Tab::Components)
                    >"Components"</button>
                <button
                    class:active=move || active.get() == Tab::Layout
                    on:click=move |_| active.set(Tab::Layout)
                >"Layout"</button>
            </div>
            <p>{move || match active.get() {
                Tab::Tokens => "디자인 토큰은 일관된 UI를 구현합니다.",
                Tab::Components => "컴포넌트 클래스는 작고 예측 가능한 상태로 유지됩니다.",
                Tab::Layout => "레이아웃 클래스는 구조와 장식을 분리합니다.",
            }}</p>
        </section>
    }
}
