use leptos::*;
use leptos_meta::*;
use crate::components::Dashboard;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="leptos" href="/style.css"/>
        <Title text="Quant Dashboard - Binomial Option Pricing"/>
        <Meta name="description" content="Interactive dashboard for binomial option pricing"/>

        <main class="min-h-screen bg-gray-50">
            <Dashboard/>
        </main>
    }
}

