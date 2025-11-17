use leptos::*;
use crate::api::types::PricingResponse;

#[component]
pub fn GreeksDisplay(#[prop(into)] result: PricingResponse) -> impl IntoView {
    view! {
        <div class="grid grid-cols-2 md:grid-cols-3 gap-4 mt-4">
            {if let Some(delta) = result.delta {
                view! {
                    <div class="p-3 bg-gray-50 rounded-lg">
                        <div class="text-xs text-gray-600 mb-1">"Delta (Δ)"</div>
                        <div class="text-lg font-semibold">{format!("{:.4}", delta)}</div>
                    </div>
                }.into_view()
            } else {
                view! { <div></div> }.into_view()
            }}

            {if let Some(gamma) = result.gamma {
                view! {
                    <div class="p-3 bg-gray-50 rounded-lg">
                        <div class="text-xs text-gray-600 mb-1">"Gamma (Γ)"</div>
                        <div class="text-lg font-semibold">{format!("{:.6}", gamma)}</div>
                    </div>
                }.into_view()
            } else {
                view! { <div></div> }.into_view()
            }}

            {if let Some(vega) = result.vega {
                view! {
                    <div class="p-3 bg-gray-50 rounded-lg">
                        <div class="text-xs text-gray-600 mb-1">"Vega (ν)"</div>
                        <div class="text-lg font-semibold">{format!("{:.4}", vega)}</div>
                    </div>
                }.into_view()
            } else {
                view! { <div></div> }.into_view()
            }}

            {if let Some(theta) = result.theta {
                view! {
                    <div class="p-3 bg-gray-50 rounded-lg">
                        <div class="text-xs text-gray-600 mb-1">"Theta (Θ)"</div>
                        <div class="text-lg font-semibold">{format!("{:.4}", theta)}</div>
                    </div>
                }.into_view()
            } else {
                view! { <div></div> }.into_view()
            }}

            {if let Some(rho) = result.rho {
                view! {
                    <div class="p-3 bg-gray-50 rounded-lg">
                        <div class="text-xs text-gray-600 mb-1">"Rho (ρ)"</div>
                        <div class="text-lg font-semibold">{format!("{:.4}", rho)}</div>
                    </div>
                }.into_view()
            } else {
                view! { <div></div> }.into_view()
            }}
        </div>
    }
}

