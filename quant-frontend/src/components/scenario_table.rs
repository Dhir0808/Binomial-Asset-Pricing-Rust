use leptos::*;
use crate::api::types::{OptionType, OptionStyle, Scenario, ScenarioRequest, ScenarioResponse};
use crate::api::compare_scenarios;

#[component]
pub fn ScenarioTable(
    spot: ReadSignal<f64>,
    strike: ReadSignal<f64>,
    maturity: ReadSignal<f64>,
    option_type: ReadSignal<OptionType>,
    rate: ReadSignal<f64>,
    volatility: ReadSignal<f64>,
    dividend: ReadSignal<f64>,
    steps: ReadSignal<usize>,
) -> impl IntoView {
    let (scenarios_result, set_scenarios_result) = create_signal(None::<ScenarioResponse>);
    let (loading, set_loading) = create_signal(false);

    let compare = move |_| {
        set_loading.set(true);

        spawn_local(async move {
            // Create 4 scenarios: base, higher vol, longer maturity, different strike
            let base_scenario = Scenario {
                name: "Base Case".to_string(),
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

            let high_vol_scenario = Scenario {
                name: "Higher Vol (+10%)".to_string(),
                spot: spot.get(),
                strike: strike.get(),
                maturity: maturity.get(),
                option_type: option_type.get(),
                style: OptionStyle::European,
                rate: rate.get(),
                volatility: volatility.get() * 1.5,
                dividend_yield: dividend.get(),
                steps: steps.get(),
            };

            let longer_maturity_scenario = Scenario {
                name: "Longer Maturity (+50%)".to_string(),
                spot: spot.get(),
                strike: strike.get(),
                maturity: maturity.get() * 1.5,
                option_type: option_type.get(),
                style: OptionStyle::European,
                rate: rate.get(),
                volatility: volatility.get(),
                dividend_yield: dividend.get(),
                steps: steps.get(),
            };

            let different_strike_scenario = Scenario {
                name: "Strike +10%".to_string(),
                spot: spot.get(),
                strike: strike.get() * 1.1,
                maturity: maturity.get(),
                option_type: option_type.get(),
                style: OptionStyle::European,
                rate: rate.get(),
                volatility: volatility.get(),
                dividend_yield: dividend.get(),
                steps: steps.get(),
            };

            let req = ScenarioRequest {
                scenarios: vec![
                    base_scenario,
                    high_vol_scenario,
                    longer_maturity_scenario,
                    different_strike_scenario,
                ],
            };

            match compare_scenarios(req).await {
                Ok(result) => {
                    set_scenarios_result.set(Some(result));
                }
                Err(e) => {
                    logging::log!("Error comparing scenarios: {}", e);
                }
            }

            set_loading.set(false);
        });
    };

    view! {
        <div class="bg-white rounded-lg shadow-md p-6">
            <h2 class="text-2xl font-bold mb-4">"Scenario Comparison"</h2>
            
            <button
                class="mb-4 bg-indigo-600 text-white py-2 px-4 rounded-md hover:bg-indigo-700 disabled:bg-gray-400"
                on:click=compare
                prop:disabled=move || loading.get()
            >
                {move || if loading.get() { "Comparing..." } else { "Compare Scenarios" }}
            </button>

            {move || {
                if let Some(result) = scenarios_result.get() {
                    view! {
                        <div class="overflow-x-auto">
                            <table class="min-w-full divide-y divide-gray-200">
                                <thead class="bg-gray-50">
                                    <tr>
                                        <th class="px-4 py-3 text-left text-xs font-medium text-gray-500 uppercase">"Scenario"</th>
                                        <th class="px-4 py-3 text-right text-xs font-medium text-gray-500 uppercase">"Price"</th>
                                        <th class="px-4 py-3 text-right text-xs font-medium text-gray-500 uppercase">"Delta"</th>
                                        <th class="px-4 py-3 text-right text-xs font-medium text-gray-500 uppercase">"Gamma"</th>
                                        <th class="px-4 py-3 text-right text-xs font-medium text-gray-500 uppercase">"Vega"</th>
                                        <th class="px-4 py-3 text-right text-xs font-medium text-gray-500 uppercase">"Theta"</th>
                                        <th class="px-4 py-3 text-right text-xs font-medium text-gray-500 uppercase">"Rho"</th>
                                    </tr>
                                </thead>
                                <tbody class="bg-white divide-y divide-gray-200">
                                    {result.results.iter().map(|scenario| {
                                        view! {
                                            <tr class="hover:bg-gray-50">
                                                <td class="px-4 py-4 whitespace-nowrap text-sm font-medium text-gray-900">
                                                    {&scenario.name}
                                                </td>
                                                <td class="px-4 py-4 whitespace-nowrap text-sm text-right text-gray-900">
                                                    {format!("${:.4}", scenario.price)}
                                                </td>
                                                <td class="px-4 py-4 whitespace-nowrap text-sm text-right text-gray-700">
                                                    {format!("{:.4}", scenario.delta)}
                                                </td>
                                                <td class="px-4 py-4 whitespace-nowrap text-sm text-right text-gray-700">
                                                    {format!("{:.6}", scenario.gamma)}
                                                </td>
                                                <td class="px-4 py-4 whitespace-nowrap text-sm text-right text-gray-700">
                                                    {format!("{:.4}", scenario.vega)}
                                                </td>
                                                <td class="px-4 py-4 whitespace-nowrap text-sm text-right text-gray-700">
                                                    {format!("{:.4}", scenario.theta)}
                                                </td>
                                                <td class="px-4 py-4 whitespace-nowrap text-sm text-right text-gray-700">
                                                    {format!("{:.4}", scenario.rho)}
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                        
                        <div class="mt-4 p-3 bg-gray-50 rounded-lg text-sm">
                            <p class="text-gray-700">
                                <strong>"Analysis:"</strong> " Compare how different market conditions affect "
                                "the option price and Greeks. Notice how volatility changes affect Vega, "
                                "and how time to maturity affects Theta."
                            </p>
                        </div>
                    }.into_view()
                } else {
                    view! {
                        <p class="text-gray-500 text-center py-8">
                            "Click 'Compare Scenarios' to analyze multiple scenarios side by side"
                        </p>
                    }.into_view()
                }
            }}
        </div>
    }
}

