use leptos::*;
use crate::api::types::BinomialParams;

#[component]
pub fn TechnicalPanel(
    params_result: ReadSignal<Option<BinomialParams>>,
) -> impl IntoView {
    view! {
        <div class="bg-white rounded-lg shadow-md p-6">
            <h2 class="text-2xl font-bold mb-4">"Under the Hood"</h2>
            {move || {
                if let Some(params) = params_result.get() {
                    view! {
                        <div class="space-y-3">
                            <p class="text-gray-600 mb-4">
                                "Binomial model parameters computed using the Cox-Ross-Rubinstein (CRR) method:"
                            </p>

                            <div class="grid grid-cols-2 md:grid-cols-3 gap-4">
                                <div class="p-3 bg-blue-50 rounded-lg">
                                    <div class="text-xs text-gray-600 mb-1">"Time Step (Δt)"</div>
                                    <div class="text-lg font-semibold text-blue-700">
                                        {format!("{:.6}", params.dt)}
                                    </div>
                                </div>

                                <div class="p-3 bg-green-50 rounded-lg">
                                    <div class="text-xs text-gray-600 mb-1">"Up Factor (u)"</div>
                                    <div class="text-lg font-semibold text-green-700">
                                        {format!("{:.6}", params.u)}
                                    </div>
                                </div>

                                <div class="p-3 bg-red-50 rounded-lg">
                                    <div class="text-xs text-gray-600 mb-1">"Down Factor (d)"</div>
                                    <div class="text-lg font-semibold text-red-700">
                                        {format!("{:.6}", params.d)}
                                    </div>
                                </div>

                                <div class="p-3 bg-purple-50 rounded-lg">
                                    <div class="text-xs text-gray-600 mb-1">"Risk-Neutral Prob (p)"</div>
                                    <div class="text-lg font-semibold text-purple-700">
                                        {format!("{:.6}", params.p)}
                                    </div>
                                </div>

                                <div class="p-3 bg-yellow-50 rounded-lg">
                                    <div class="text-xs text-gray-600 mb-1">"Discount Factor"</div>
                                    <div class="text-lg font-semibold text-yellow-700">
                                        {format!("{:.6}", params.discount)}
                                    </div>
                                </div>

                                <div class="p-3 bg-indigo-50 rounded-lg">
                                    <div class="text-xs text-gray-600 mb-1">"CRR Check (u×d)"</div>
                                    <div class="text-lg font-semibold text-indigo-700">
                                        {format!("{:.6}", params.u * params.d)}
                                    </div>
                                </div>
                            </div>

                            <div class="mt-4 p-3 bg-gray-50 rounded-lg text-sm">
                                <p class="text-gray-700">
                                    <strong>"Note:"</strong> " In the CRR model, u × d = 1, and the risk-neutral probability p should be between 0 and 1."
                                </p>
                            </div>
                        </div>
                    }.into_view()
                } else {
                    view! {
                        <p class="text-gray-500 text-center py-8">
                            "Calculate a price to see model parameters"
                        </p>
                    }.into_view()
                }
            }}
        </div>
    }
}

