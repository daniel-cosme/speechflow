use leptos::*;
use leptos::prelude::*;

#[component]
pub fn Card(
    #[prop(optional)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div class={format!("bg-white rounded-2xl border border-slate-200 shadow-sm {}", class)}>
            {children()}
        </div>
    }
}

#[component]
pub fn CardHeader(children: Children) -> impl IntoView {
    view! {
        <div class="px-6 py-4 border-b border-slate-100">
            {children()}
        </div>
    }
}

#[component]
pub fn CardBody(children: Children) -> impl IntoView {
    view! {
        <div class="p-6">
            {children()}
        </div>
    }
}
