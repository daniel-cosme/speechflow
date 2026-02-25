use leptos::*;
use leptos::prelude::*;

#[component]
pub fn AppLayout(children: Children) -> impl IntoView {
    view! {
        <div class="flex h-screen bg-slate-50">
            <Sidebar />
            <div class="flex-1 flex flex-col">
                <Header />
                <main class="flex-1 overflow-y-auto">
                    {children()}
                </main>
            </div>
        </div>
    }
}

#[component]
fn Header() -> impl IntoView {
    view! {
        <header class="bg-white border-b border-slate-200 h-16 sticky top-0 z-40 flex items-center px-8 gap-4">
            <div>
                <div class="text-lg font-bold text-slate-900">Dashboard</div>
                <div class="text-xs text-slate-400">Seg, 22 Fev 2025</div>
            </div>
            <div class="ml-auto flex items-center gap-4">
                <div class="flex items-center gap-2 bg-slate-100 rounded-lg px-3 py-2 focus-within:bg-white focus-within:border focus-within:border-blue-500">
                    <span>🔍</span>
                    <input type="text" placeholder="Buscar pacientes..." class="bg-transparent outline-none text-sm text-slate-700" />
                </div>
                <button class="w-9 h-9 flex items-center justify-center hover:bg-slate-100 rounded-lg text-lg">
                    🔔
                </button>
                <button class="px-4 py-2 bg-blue-600 text-white rounded-lg text-sm font-medium hover:bg-blue-700">
                    + Nova Consulta
                </button>
                <div class="w-9 h-9 rounded-full bg-blue-600 text-white flex items-center justify-center text-xs font-bold">
                    DA
                </div>
            </div>
        </header>
    }
}

#[component]
fn Sidebar() -> impl IntoView {
    view! {
        <aside class="w-60 bg-slate-900 text-white flex flex-col fixed h-screen overflow-y-auto">
            <div class="p-5 border-b border-slate-700 flex items-center gap-3">
                <div class="w-8 h-8 bg-blue-600 rounded-lg flex items-center justify-center text-lg">
                    👶
                </div>
                <div class="font-bold text-lg">
                    Speech<span class="text-blue-400">Flow</span>
                </div>
            </div>
            <nav class="flex-1 p-4 space-y-2">
                <div class="text-xs font-bold text-slate-500 px-2 mb-3 uppercase tracking-widest">Principal</div>
                <a href="/dashboard" class="flex items-center gap-3 px-3 py-2 rounded-lg hover:bg-slate-800 active:bg-blue-600 bg-blue-600 text-white">
                    <span>📊</span>
                    <span class="text-sm font-medium">Dashboard</span>
                </a>
                <a href="#" class="flex items-center gap-3 px-3 py-2 rounded-lg hover:bg-slate-800 text-slate-400">
                    <span>👥</span>
                    <span class="text-sm font-medium">Pacientes</span>
                </a>
                <a href="#" class="flex items-center gap-3 px-3 py-2 rounded-lg hover:bg-slate-800 text-slate-400">
                    <span>📅</span>
                    <span class="text-sm font-medium">Agenda</span>
                    <span class="ml-auto bg-blue-600 text-white text-xs font-bold px-2 py-1 rounded-full">4</span>
                </a>
                <a href="#" class="flex items-center gap-3 px-3 py-2 rounded-lg hover:bg-slate-800 text-slate-400">
                    <span>📊</span>
                    <span class="text-sm font-medium">Relatórios</span>
                </a>

                <div class="text-xs font-bold text-slate-500 px-2 mt-6 mb-3 uppercase tracking-widest">Clínica</div>
                <a href="#" class="flex items-center gap-3 px-3 py-2 rounded-lg hover:bg-slate-800 text-slate-400">
                    <span>👨‍⚕️</span>
                    <span class="text-sm font-medium">Terapeutas</span>
                </a>
                <a href="#" class="flex items-center gap-3 px-3 py-2 rounded-lg hover:bg-slate-800 text-slate-400">
                    <span>⚙️</span>
                    <span class="text-sm font-medium">Configurações</span>
                </a>
            </nav>

            <div class="p-4 border-t border-slate-700">
                <div class="flex items-center gap-3 p-2 rounded-lg hover:bg-slate-800 cursor-pointer">
                    <div class="w-8 h-8 rounded-full bg-blue-600 text-white flex items-center justify-center text-xs font-bold">
                        DA
                    </div>
                    <div class="flex-1">
                        <div class="text-sm font-semibold text-white">Dra. Ana Silva</div>
                        <div class="text-xs text-slate-500">Administradora</div>
                    </div>
                </div>
            </div>
        </aside>
    }
}
