use leptos::*;
use leptos::prelude::*;

#[component]
pub fn PrimaryButton(children: Children) -> impl IntoView {
    view! {
        <button class="px-4 py-2 bg-blue-600 text-white rounded-lg text-sm font-medium hover:bg-blue-700 transition-colors">
            {children()}
        </button>
    }
}

#[component]
pub fn SecondaryButton(children: Children) -> impl IntoView {
    view! {
        <button class="px-4 py-2 bg-white text-slate-700 border border-slate-200 rounded-lg text-sm font-medium hover:bg-slate-50 transition-colors">
            {children()}
        </button>
    }
}

#[component]
pub fn GhostButton(children: Children) -> impl IntoView {
    view! {
        <button class="px-4 py-2 text-blue-600 hover:bg-blue-50 rounded-lg text-sm font-medium transition-colors">
            {children()}
        </button>
    }
}
