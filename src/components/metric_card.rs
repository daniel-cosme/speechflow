use leptos::*;
use leptos::prelude::*;

#[component]
pub fn MetricCard(
    title: String,
    value: String,
    label: String,
    icon: String,
    delta: Option<String>,
    color: String,
) -> impl IntoView {
    let _ = title; // Não usado no componente visualmente, mas necessário para a props do Leptos

    view! {
        <div class={format!("bg-white rounded-2xl p-6 border border-slate-200 shadow-sm relative overflow-hidden {}", color)}>
            <div class={format!("w-10 h-10 rounded-lg flex items-center justify-center text-lg mb-3 {}", match color.as_str() {
                "blue" => "bg-blue-100 text-blue-600",
                "green" => "bg-green-100 text-green-600",
                "amber" => "bg-amber-100 text-amber-500",
                "purple" => "bg-purple-100 text-purple-500",
                _ => "bg-slate-100 text-slate-600",
            })}>
                {icon}
            </div>
            <div class="text-3xl font-bold text-slate-900">{value}</div>
            <div class="text-sm text-slate-500 mt-1">{label}</div>
            {delta.map(|d| {
                let is_positive = d.starts_with("↑");
                let color_class = if is_positive { "text-green-600" } else { "text-red-500" };
                view! {
                    <div class={format!("flex items-center gap-1 mt-2 text-xs font-semibold {}", color_class)}>
                        {d}
                    </div>
                }
            })}
        </div>
    }
}
