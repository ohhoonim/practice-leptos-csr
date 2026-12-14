use leptos::prelude::*;
use leptos_router::{components::{A, Outlet, ParentRoute, Route, Router, Routes, }, hooks::{use_navigate, use_params_map}, path};

use crate::{components::NavBar, models::User};

mod components;
mod models;
mod routes;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <main>
                <h2>Routing</h2>
                <NavBar />
                <Routes fallback=move || view! { <NotFoundPage /> }>
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/about") view=AboutPage />
                    <Route path=path!("/contact") view=ContactPage />
                    <Route path=path!("/users") view=UserListPage />
                    <Route path=path!("/users/:id") view=UserDetailPage />
                    <ParentRoute path=path!("/dashboard") view=DashboardLayout>
                        <Route path=path!("") view=DashboardHome />
                        <Route path=path!("/settings") view=DashboardSettings />
                    </ParentRoute>
                </Routes>
            </main>
        </Router>
    }
}



#[component]
pub fn DashboardSettings() -> impl IntoView {
    view! { <h2>Dashboard Settings</h2> }
}
#[component]
pub fn DashboardHome() -> impl IntoView {
    view! { <h2>Dashboard Home</h2> }
}
#[component]
pub fn DashboardLayout() -> impl IntoView {
    view! {
        <section class="panel dashboard">
            <aside>
                <h2>"Dashboard"</h2>
                <A href="/dashboard" exact=true>
                    "Overview"
                </A>
                <A href="/dashboard/settings">"Settings"</A>
            </aside>
            <div class="dashboard-body">
                <Outlet />
            </div>
        </section>
    }
}
#[component]
pub fn UserDetailPage() -> impl IntoView {
    let params = use_params_map();
    let user_id = move || params.read().get("id").unwrap_or_default();
    view! { 
        <h2>User Detail page</h2> 
        <h3>{user_id}</h3>
        <A href="/users">Back to users</A>
    }
}

#[component]
pub fn UserListPage() -> impl IntoView {

    let user_list = move || {
            User::init_users().into_iter()
                .map(|user| view! {
                    <li>
                        <A href=format!("/users/{}", user.id)>{user.id}: {user.name}</A>
                    </li>
                }).collect_view()
        };

    view! {
        <h2>User List Page</h2>
        <ul>{user_list}</ul>
    }
}

#[component]
pub fn ContactPage() -> impl IntoView {
    view! { <h2>Contact page</h2> }
}

#[component]
pub fn AboutPage() -> impl IntoView {
    view! { <h2>About page</h2> }
}

#[component]
pub fn HomePage() -> impl IntoView {
    let navigate = use_navigate().clone();
    view! { 
        <h2>Home page</h2> 
        <button on:click=move|_| navigate("/dashboard", Default::default()) >
            go to dashboard
        </button>
    }
}

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! { <h2>Not Found</h2> }
}