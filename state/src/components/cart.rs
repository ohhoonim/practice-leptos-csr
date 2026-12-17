use leptos::prelude::*;

use crate::model::cart::CartItem;

#[component]
pub fn CartSummary() -> impl IntoView {
    let cart_items = vec![
        CartItem {
            id: 1,
            name: "glasses".to_string(),
            price: 2000_f64,
            qty: 1,
        },
        CartItem {
            id: 2,
            name: "shoes".to_string(),
            price: 1000_f64,
            qty: 1,
        },
    ];

    let carts = RwSignal::new(Vec::<CartItem>::new());

    provide_context(carts);

    view! {
        <h2>Cart Summary</h2>
        <For each=move || cart_items.clone()
            key=|item| item.id
            children=move |item| {
                view!{
                    <ProductCard id=item.id name=item.name price=item.price/>
                }
            }
        />
        <ul>

            <For each=move || carts.get()
                key=|item| format!("{}{}{}", item.id, item.name, item.qty)
                children=move |item| {
                    view!{
                        <li>{item.name}-{item.price}-{item.qty} </li>
                    }
                }
            />
        </ul>
    }
}

#[component]
fn ProductCard(id: u32, #[prop(into)] name: String, price: f64) -> impl IntoView {
    let cart = use_context::<RwSignal<Vec<CartItem>>>().expect("cart context");
    let name_for_click = name.clone();

    view! {
        <article class="card">
            <strong>{name}</strong>
            <p>{format!("${price:.2}")}</p>
            <button on:click=move |_| {
                cart.update(|items| {
                    if let Some(existing) = items.iter_mut().find(|item| item.id == id) {
                        existing.qty += 1;
                    } else {
                        items.push(CartItem { id, name: name_for_click.clone(), price, qty: 1 });
                    }
                });
            }>"Add to Cart"</button>
        </article>
    }
}
