use leptos::*;
use leptos::prelude::*;

#[component]
pub fn Chart() -> impl IntoView {
    view! {
        <div class="h-48 flex items-end gap-2 px-1">
            <div class="flex-1 bg-blue-500 rounded-t opacity-70" style="height: 60%"></div>
            <div class="flex-1 bg-blue-500 rounded-t opacity-75" style="height: 75%"></div>
            <div class="flex-1 bg-blue-500 rounded-t opacity-70" style="height: 55%"></div>
            <div class="flex-1 bg-blue-500 rounded-t opacity-80" style="height: 90%"></div>
            <div class="flex-1 bg-blue-500 rounded-t opacity-80" style="height: 70%"></div>
            <div class="flex-1 bg-blue-500 rounded-t opacity-85" style="height: 80%"></div>
            <div class="flex-1 bg-blue-500 rounded-t opacity-75" style="height: 65%"></div>
            <div class="flex-1 bg-blue-600 rounded-t" style="height: 100%"></div>
        </div>
        <div class="flex gap-2 mt-2 px-1 text-xs text-slate-400 font-mono">
            <span class="flex-1 text-center">S1</span>
            <span class="flex-1 text-center">S2</span>
            <span class="flex-1 text-center">S3</span>
            <span class="flex-1 text-center">S4</span>
            <span class="flex-1 text-center">S5</span>
            <span class="flex-1 text-center">S6</span>
            <span class="flex-1 text-center">S7</span>
            <span class="flex-1 text-center">S8</span>
        </div>
    }
}
