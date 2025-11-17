use leptos::*;
use crate::api::types::TreeResponse;

#[component]
pub fn TreeVisualizer(
    tree_result: ReadSignal<Option<TreeResponse>>,
    steps: ReadSignal<usize>,
) -> impl IntoView {
    let (current_step, set_current_step) = create_signal(0_usize);

    view! {
        <div class="bg-white rounded-lg shadow-md p-6">
            <h2 class="text-2xl font-bold mb-4">"Binomial Tree Visualization"</h2>
            {move || {
                if let Some(tree) = tree_result.get() {
                    let max_step = tree.nodes.len() - 1;
                    view! {
                        <div class="space-y-4">
                            <div class="flex items-center gap-4">
                                <label class="text-sm font-medium text-gray-700">
                                    "View Step:"
                                </label>
                                <input
                                    type="range"
                                    min="0"
                                    max=max_step
                                    class="flex-1"
                                    prop:value=move || current_step.get()
                                    on:input=move |ev| {
                                        if let Ok(val) = event_target_value(&ev).parse() {
                                            set_current_step.set(val);
                                        }
                                    }
                                />
                                <span class="text-sm font-medium text-gray-700">
                                    {move || format!("{} / {}", current_step.get(), max_step)}
                                </span>
                            </div>

                            <div class="overflow-x-auto">
                                <div class="inline-block min-w-full">
                                    {move || {
                                        let step = current_step.get().min(max_step);
                                        let nodes = &tree.nodes[step];
                                        
                                        view! {
                                            <div class="space-y-2">
                                                <div class="text-sm text-gray-600 mb-2">
                                                    {format!("Step {}: {} node(s)", step, nodes.len())}
                                                </div>
                                                <div class="flex flex-wrap gap-2">
                                                    {nodes.iter().enumerate().map(|(idx, node)| {
                                                        view! {
                                                            <div class="p-3 bg-blue-50 border border-blue-200 rounded-lg text-sm">
                                                                <div class="font-medium text-blue-700">
                                                                    {format!("Node {}", idx)}
                                                                </div>
                                                                <div class="text-xs mt-1">
                                                                    <div>"Stock: " <span class="font-semibold">{format!("${:.2}", node.stock_price)}</span></div>
                                                                    <div>"Value: " <span class="font-semibold">{format!("${:.4}", node.option_value)}</span></div>
                                                                </div>
                                                            </div>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </div>
                                        }
                                    }}
                                </div>
                            </div>

                            <div class="mt-4 p-3 bg-gray-50 rounded-lg text-sm">
                                <p class="text-gray-700">
                                    <strong>"Tip:"</strong> " Use the slider to navigate through the tree. "
                                    "At step 0, you see the option price. At the final step, you see the payoffs."
                                </p>
                            </div>
                        </div>
                    }.into_view()
                } else {
                    view! {
                        <div class="text-center py-8">
                            <p class="text-gray-500 mb-2">
                                "Click 'Show Tree' to visualize the binomial tree"
                            </p>
                            <p class="text-sm text-gray-400">
                                {format!("(Tree visualization works best for N ≤ 15. Current N = {})", steps.get())}
                            </p>
                        </div>
                    }.into_view()
                }
            }}
        </div>
    }
}

