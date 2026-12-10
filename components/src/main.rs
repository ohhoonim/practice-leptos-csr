use leptos::{attr::any_attribute::AnyAttribute, prelude::*};
fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    view! {
        <Card title="버튼 유형" attr:id="t">
            <Button label="조회" />
            <Button label="수정" variant=ButtonVariant::Danger />
            <Button label="삭제" variant=ButtonVariant::Secondary />
        </Card>

    }
}

#[component]
fn Card(
    #[prop(into)] title: String,
    #[prop(optional)] subtitle: Option<String>,
    children: Children,
    #[prop(attrs)] attributes: Vec<AnyAttribute>,
) -> impl IntoView {
    view! {
        <div class="card" {..attributes}>
            <div class="heading">
                <h3>{title}</h3>
                {subtitle.map(|s| view! { <p>{s}</p> })}
            </div>
            <div class="section">{children()}</div>
        </div>
    }
}

#[derive(Clone, Copy)]
enum ButtonVariant {
    Primary,
    Secondary,
    Danger,
    Ghost,
}

#[component]
fn Button(
    #[prop(into)] label: String,
    #[prop(default=ButtonVariant::Primary)] variant: ButtonVariant,
) -> impl IntoView {
    let (bg, text_color) = match variant {
        ButtonVariant::Primary => ("#1d4ed8", "white"),
        ButtonVariant::Secondary => ("#6b7280", "white"),
        ButtonVariant::Danger => ("#dc2626", "white"),
        ButtonVariant::Ghost => ("transparent", "#374151"),
    };

    view! {
        <button style:background=bg style:color=text_color>
            {label}
        </button>
    }
}
