use leptos::*;
use crate::api::types::{OptionType, PricingResponse, TreeResponse, ConvergenceResponse, BinomialParams};
use crate::components::*;

#[component]
pub fn Dashboard() -> impl IntoView {
    // State for option parameters
    let (spot, set_spot) = create_signal(100.0);
    let (strike, set_strike) = create_signal(100.0);
    let (maturity, set_maturity) = create_signal(1.0);
    let (option_type, set_option_type) = create_signal(OptionType::Call);
    let (rate, set_rate) = create_signal(0.05);
    let (volatility, set_volatility) = create_signal(0.2);
    let (dividend, set_dividend) = create_signal(0.0);
    let (steps, set_steps) = create_signal(50_usize);

    // State for results
    let (pricing_result, set_pricing_result) = create_signal(None::<PricingResponse>);
    let (tree_result, set_tree_result) = create_signal(None::<TreeResponse>);
    let (convergence_result, set_convergence_result) = create_signal(None::<ConvergenceResponse>);
    let (params_result, set_params_result) = create_signal(None::<BinomialParams>);

    view! {
        <div class="container mx-auto p-4 md:p-6">
            <header class="mb-8">
                <h1 class="text-4xl font-bold text-gray-900 mb-2">
                    "Binomial Option Pricing Dashboard"
                </h1>
                <p class="text-gray-600">
                    "Interactive visualization of the binomial option pricing model"
                </p>
            </header>

            <div class="grid grid-cols-1 lg:grid-cols-3 gap-6">
                // Left column: Input Panel
                <div class="lg:col-span-1">
                    <InputPanel
                        spot=spot
                        set_spot=set_spot
                        strike=strike
                        set_strike=set_strike
                        maturity=maturity
                        set_maturity=set_maturity
                        option_type=option_type
                        set_option_type=set_option_type
                        rate=rate
                        set_rate=set_rate
                        volatility=volatility
                        set_volatility=set_volatility
                        dividend=dividend
                        set_dividend=set_dividend
                        steps=steps
                        set_steps=set_steps
                        set_pricing_result=set_pricing_result
                        set_tree_result=set_tree_result
                        set_convergence_result=set_convergence_result
                        set_params_result=set_params_result
                    />
                </div>

                // Right columns: Results
                <div class="lg:col-span-2 space-y-6">
                    // Pricing result and Greeks
                    <div class="bg-white rounded-lg shadow-md p-6">
                        <h2 class="text-2xl font-bold mb-4">"Option Price"</h2>
                        {move || {
                            if let Some(result) = pricing_result.get() {
                                view! {
                                    <div class="space-y-4">
                                        <div class="text-center p-6 bg-blue-50 rounded-lg">
                                            <div class="text-sm text-gray-600 mb-2">"Option Value"</div>
                                            <div class="text-4xl font-bold text-blue-600">
                                                {format!("${:.4}", result.price)}
                                            </div>
                                        </div>
                                        <GreeksDisplay result=result.clone()/>
                                    </div>
                                }.into_view()
                            } else {
                                view! {
                                    <p class="text-gray-500 text-center py-8">
                                        "Click 'Calculate Price' to see results"
                                    </p>
                                }.into_view()
                            }
                        }}
                    </div>

                    // Technical Panel
                    <TechnicalPanel params_result=params_result/>

                    // Tree Visualizer
                    <TreeVisualizer tree_result=tree_result steps=steps/>

                    // Convergence Chart
                    <ConvergenceChart convergence_result=convergence_result/>

                    // Scenario Table
                    <ScenarioTable
                        spot=spot
                        strike=strike
                        maturity=maturity
                        option_type=option_type
                        rate=rate
                        volatility=volatility
                        dividend=dividend
                        steps=steps
                    />
                </div>
            </div>
        </div>
    }
}

