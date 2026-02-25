use leptos::*;
use leptos::prelude::*;

#[component]
pub fn StatusBadge(
    status: String,
    icon: String,
) -> impl IntoView {
    let (bg_color, text_color) = match status.as_str() {
        "confirmed" => ("bg-green-100", "text-green-600"),
        "pending" => ("bg-amber-100", "text-amber-500"),
        "cancelled" => ("bg-red-100", "text-red-500"),
        "completed" => ("bg-blue-100", "text-blue-700"),
        "new" => ("bg-purple-100", "text-purple-500"),
        _ => ("bg-slate-100", "text-slate-600"),
    };

    view! {
        <span class={format!("px-3 py-1 rounded-full text-xs font-semibold {} {}", bg_color, text_color)}>
            {icon} {status}
        </span>
    }
}

#[component]
pub fn Tag(
    tag: String,
    color: String,
) -> impl IntoView {
    let (bg_color, text_color) = match color.as_str() {
        "blue" => ("bg-blue-100", "text-blue-700"),
        "green" => ("bg-green-100", "text-green-600"),
        "amber" => ("bg-amber-100", "text-amber-500"),
        "purple" => ("bg-purple-100", "text-purple-500"),
        _ => ("bg-slate-100", "text-slate-600"),
    };

    view! {
        <span class={format!("px-3 py-1 rounded-full text-xs font-semibold {} {}", bg_color, text_color)}>
            {tag}
        </span>
    }
}
