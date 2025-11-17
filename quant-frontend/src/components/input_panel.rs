use leptos::*;
use crate::api::types::{OptionType, OptionStyle, PricingRequest, PricingResponse, TreeRequest, TreeResponse, ConvergenceRequest, ConvergenceResponse, ParamsRequest, BinomialParams};
use crate::api::{price_option, get_tree, get_convergence, get_params};

#[component]
pub fn InputPanel(
    spot: ReadSignal<f64>,
    set_spot: WriteSignal<f64>,
    strike: ReadSignal<f64>,
    set_strike: WriteSignal<f64>,
    maturity: ReadSignal<f64>,
    set_maturity: WriteSignal<f64>,
    option_type: ReadSignal<OptionType>,
    set_option_type: WriteSignal<OptionType>,
    rate: ReadSignal<f64>,
    set_rate: WriteSignal<f64>,
    volatility: ReadSignal<f64>,
    set_volatility: WriteSignal<f64>,
    dividend: ReadSignal<f64>,
    set_dividend: WriteSignal<f64>,
    steps: ReadSignal<usize>,
    set_steps: WriteSignal<usize>,
    set_pricing_result: WriteSignal<Option<PricingResponse>>,
    set_tree_result: WriteSignal<Option<TreeResponse>>,
    set_convergence_result: WriteSignal<Option<ConvergenceResponse>>,
    set_params_result: WriteSignal<Option<BinomialParams>>,
) -> impl IntoView {
    let (loading, set_loading) = create_signal(false);
    let (error, set_error) = create_signal(None::<String>);

    let calculate_price = move |_| {
        set_loading.set(true);
        set_error.set(None);

        spawn_local(async move {
            let req = PricingRequest {
                spot: spot.get(),
                strike: strike.get(),
                maturity: maturity.get(),
                option_type: option_type.get(),
                style: OptionStyle::European,
                rate: rate.get(),
                volatility: volatility.get(),
                dividend_yield: dividend.get(),
                steps: steps.get(),
            };

            match price_option(req).await {
                Ok(result) => {
                    set_pricing_result.set(Some(result));
                    set_error.set(None);
                }
                Err(e) => {
                    set_error.set(Some(e));
                }
            }

            // Also fetch parameters
            let params_req = ParamsRequest {
                spot: spot.get(),
                strike: strike.get(),
                maturity: maturity.get(),
                rate: rate.get(),
                volatility: volatility.get(),
                dividend_yield: dividend.get(),
                steps: steps.get(),
            };

            if let Ok(params_response) = get_params(params_req).await {
                set_params_result.set(Some(params_response.params));
            }

            set_loading.set(false);
        });
    };

    let show_tree = move |_| {
        if steps.get() > 15 {
            set_error.set(Some("Tree visualization only works for steps <= 15".to_string()));
            return;
        }

        set_loading.set(true);
        set_error.set(None);

        spawn_local(async move {
            let req = TreeRequest {
                spot: spot.get(),
                strike: strike.get(),
                maturity: maturity.get(),
                option_type: option_type.get(),
                style: OptionStyle::European,
                rate: rate.get(),
                volatility: volatility.get(),
                dividend_yield: dividend.get(),
                steps: steps.get(),
            };

            match get_tree(req).await {
                Ok(result) => {
                    set_tree_result.set(Some(result));
                    set_error.set(None);
                }
                Err(e) => {
                    set_error.set(Some(e));
                }
            }

            set_loading.set(false);
        });
    };

    let show_convergence = move |_| {
        set_loading.set(true);
        set_error.set(None);

        spawn_local(async move {
            let req = ConvergenceRequest {
                spot: spot.get(),
                strike: strike.get(),
                maturity: maturity.get(),
                option_type: option_type.get(),
                style: OptionStyle::European,
                rate: rate.get(),
                volatility: volatility.get(),
                dividend_yield: dividend.get(),
                step_values: None,
            };

            match get_convergence(req).await {
                Ok(result) => {
                    set_convergence_result.set(Some(result));
                    set_error.set(None);
                }
                Err(e) => {
                    set_error.set(Some(e));
                }
            }

            set_loading.set(false);
        });
    };

    view! {
        <div class="bg-white rounded-lg shadow-md p-6 space-y-4">
            <h2 class="text-2xl font-bold mb-4">"Input Parameters"</h2>

            // Option Parameters Section
            <div class="space-y-3">
                <h3 class="font-semibold text-gray-700">"Option Parameters"</h3>

                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">
                        "Spot Price (S)"
                    </label>
                    <input
                        type="number"
                        step="0.01"
                        class="w-full px-3 py-2 border border-gray-300 rounded-md"
                        prop:value=move || spot.get()
                        on:input=move |ev| {
                            if let Ok(val) = event_target_value(&ev).parse() {
                                set_spot.set(val);
                            }
                        }
                    />
                </div>

                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">
                        "Strike Price (K)"
                    </label>
                    <input
                        type="number"
                        step="0.01"
                        class="w-full px-3 py-2 border border-gray-300 rounded-md"
                        prop:value=move || strike.get()
                        on:input=move |ev| {
                            if let Ok(val) = event_target_value(&ev).parse() {
                                set_strike.set(val);
                            }
                        }
                    />
                </div>

                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">
                        "Time to Maturity (T) - years"
                    </label>
                    <input
                        type="number"
                        step="0.01"
                        class="w-full px-3 py-2 border border-gray-300 rounded-md"
                        prop:value=move || maturity.get()
                        on:input=move |ev| {
                            if let Ok(val) = event_target_value(&ev).parse() {
                                set_maturity.set(val);
                            }
                        }
                    />
                </div>

                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">
                        "Option Type"
                    </label>
                    <select
                        class="w-full px-3 py-2 border border-gray-300 rounded-md"
                        on:change=move |ev| {
                            let val = event_target_value(&ev);
                            if val == "Call" {
                                set_option_type.set(OptionType::Call);
                            } else {
                                set_option_type.set(OptionType::Put);
                            }
                        }
                    >
                        <option selected=move || matches!(option_type.get(), OptionType::Call)>
                            "Call"
                        </option>
                        <option selected=move || matches!(option_type.get(), OptionType::Put)>
                            "Put"
                        </option>
                    </select>
                </div>
            </div>

            // Market Parameters Section
            <div class="space-y-3 pt-4 border-t">
                <h3 class="font-semibold text-gray-700">"Market Parameters"</h3>

                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">
                        "Risk-free Rate (r) - %"
                    </label>
                    <input
                        type="number"
                        step="0.001"
                        class="w-full px-3 py-2 border border-gray-300 rounded-md"
                        prop:value=move || (rate.get() * 100.0)
                        on:input=move |ev| {
                            if let Ok(val) = event_target_value(&ev).parse::<f64>() {
                                set_rate.set(val / 100.0);
                            }
                        }
                    />
                </div>

                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">
                        "Volatility (σ) - %"
                    </label>
                    <input
                        type="number"
                        step="0.01"
                        class="w-full px-3 py-2 border border-gray-300 rounded-md"
                        prop:value=move || (volatility.get() * 100.0)
                        on:input=move |ev| {
                            if let Ok(val) = event_target_value(&ev).parse::<f64>() {
                                set_volatility.set(val / 100.0);
                            }
                        }
                    />
                </div>

                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">
                        "Dividend Yield (q) - %"
                    </label>
                    <input
                        type="number"
                        step="0.01"
                        class="w-full px-3 py-2 border border-gray-300 rounded-md"
                        prop:value=move || (dividend.get() * 100.0)
                        on:input=move |ev| {
                            if let Ok(val) = event_target_value(&ev).parse::<f64>() {
                                set_dividend.set(val / 100.0);
                            }
                        }
                    />
                </div>

                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">
                        "Number of Steps (N)"
                    </label>
                    <input
                        type="number"
                        class="w-full px-3 py-2 border border-gray-300 rounded-md"
                        prop:value=move || steps.get()
                        on:input=move |ev| {
                            if let Ok(val) = event_target_value(&ev).parse() {
                                set_steps.set(val);
                            }
                        }
                    />
                </div>
            </div>

            // Action Buttons
            <div class="space-y-2 pt-4 border-t">
                <button
                    class="w-full bg-blue-600 text-white py-2 px-4 rounded-md hover:bg-blue-700 disabled:bg-gray-400"
                    on:click=calculate_price
                    prop:disabled=move || loading.get()
                >
                    {move || if loading.get() { "Calculating..." } else { "Calculate Price" }}
                </button>

                <button
                    class="w-full bg-green-600 text-white py-2 px-4 rounded-md hover:bg-green-700 disabled:bg-gray-400"
                    on:click=show_tree
                    prop:disabled=move || { loading.get() || steps.get() > 15 }
                >
                    "Show Tree"
                </button>

                <button
                    class="w-full bg-purple-600 text-white py-2 px-4 rounded-md hover:bg-purple-700 disabled:bg-gray-400"
                    on:click=show_convergence
                    prop:disabled=move || loading.get()
                >
                    "Show Convergence"
                </button>
            </div>

            // Error Display
            {move || {
                if let Some(err) = error.get() {
                    view! {
                        <div class="mt-4 p-3 bg-red-50 border border-red-200 rounded-md">
                            <p class="text-sm text-red-700">{err}</p>
                        </div>
                    }.into_view()
                } else {
                    view! { <div></div> }.into_view()
                }
            }}
        </div>
    }
}

