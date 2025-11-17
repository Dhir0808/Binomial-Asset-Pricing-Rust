use leptos::*;
use crate::api::types::ConvergenceResponse;

#[component]
pub fn ConvergenceChart(
    convergence_result: ReadSignal<Option<ConvergenceResponse>>,
) -> impl IntoView {
    view! {
        <div class="bg-white rounded-lg shadow-md p-6">
            <h2 class="text-2xl font-bold mb-4">"Convergence Analysis"</h2>
            {move || {
                if let Some(result) = convergence_result.get() {
                    let data = &result.convergence_data;
                    
                    // Find min and max for scaling
                    let prices: Vec<f64> = data.iter().map(|p| p.price).collect();
                    let min_price = prices.iter().cloned().fold(f64::INFINITY, f64::min);
                    let max_price = prices.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                    let price_range = max_price - min_price;
                    
                    view! {
                        <div class="space-y-4">
                            <p class="text-gray-600">
                                "Option price converges as the number of steps increases. "
                                "The binomial model approaches the Black-Scholes price for large N."
                            </p>

                            <div class="overflow-x-auto">
                                <table class="min-w-full divide-y divide-gray-200">
                                    <thead class="bg-gray-50">
                                        <tr>
                                            <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">"Steps (N)"</th>
                                            <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">"Price"</th>
                                            <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase">"Δ from Previous"</th>
                                        </tr>
                                    </thead>
                                    <tbody class="bg-white divide-y divide-gray-200">
                                        {data.iter().enumerate().map(|(i, point)| {
                                            let delta = if i > 0 {
                                                Some(point.price - data[i - 1].price)
                                            } else {
                                                None
                                            };
                                            
                                            view! {
                                                <tr>
                                                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">
                                                        {point.steps}
                                                    </td>
                                                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-900">
                                                        {format!("${:.6}", point.price)}
                                                    </td>
                                                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">
                                                        {if let Some(d) = delta {
                                                            format!("{:+.6}", d)
                                                        } else {
                                                            "—".to_string()
                                                        }}
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>

                            // Simple ASCII-style chart
                            <div class="mt-6">
                                <div class="text-sm font-medium text-gray-700 mb-2">"Price vs Steps (Visual)"</div>
                                <div class="space-y-1">
                                    {data.iter().map(|point| {
                                        let bar_width = if price_range > 0.0 {
                                            ((point.price - min_price) / price_range * 100.0).max(1.0)
                                        } else {
                                            50.0
                                        };
                                        
                                        view! {
                                            <div class="flex items-center gap-2">
                                                <div class="w-12 text-xs text-gray-600 text-right">
                                                    {point.steps}
                                                </div>
                                                <div class="flex-1 bg-gray-100 rounded">
                                                    <div
                                                        class="bg-blue-500 h-6 rounded flex items-center justify-end px-2"
                                                        style:width=format!("{}%", bar_width)
                                                    >
                                                        <span class="text-xs text-white font-medium">
                                                            {format!("${:.4}", point.price)}
                                                        </span>
                                                    </div>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>

                            <div class="mt-4 p-3 bg-gray-50 rounded-lg text-sm">
                                <p class="text-gray-700">
                                    <strong>"Observation:"</strong> " As N increases, the price stabilizes and "
                                    "the changes between consecutive values decrease, indicating convergence."
                                </p>
                            </div>
                        </div>
                    }.into_view()
                } else {
                    view! {
                        <p class="text-gray-500 text-center py-8">
                            "Click 'Show Convergence' to see how the price changes with different step counts"
                        </p>
                    }.into_view()
                }
            }}
        </div>
    }
}

