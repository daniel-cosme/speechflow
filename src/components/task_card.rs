use leptos::*;
use leptos::prelude::*;

#[component]
pub fn TaskCard(
    task: String,
    due_date: String,
    status: String,
    avatar: String,
) -> impl IntoView {
    let status_color = match status.as_str() {
        "completed" => "bg-green-100 text-green-600",
        "pending" => "bg-amber-100 text-amber-500",
        "new" => "bg-purple-100 text-purple-500",
        _ => "bg-blue-100 text-blue-600",
    };

    view! {
        <div class="flex items-center gap-3 p-3 bg-slate-50 rounded-lg border border-slate-200 hover:border-blue-300 hover:bg-blue-50 transition-all cursor-pointer">
            <div class="w-8 h-8 rounded-full bg-blue-600 text-white flex items-center justify-center text-xs font-bold">
                {avatar}
            </div>
            <div class="flex-1">
                <div class="text-sm font-semibold text-slate-800">{task}</div>
                <div class="text-xs text-slate-500 mt-1">📅 {due_date}</div>
            </div>
            <span class={format!("px-2 py-1 rounded-full text-xs font-semibold {}", status_color)}>
                {status}
            </span>
        </div>
    }
}
