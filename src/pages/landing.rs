use leptos::*;
use leptos::prelude::*;

#[component]
pub fn LandingPage() -> impl IntoView {
    view! {
        <div class="bg-white">
            {/* Hero */}
            <div class="relative overflow-hidden pt-16">
                <div class="absolute inset-0 bg-gradient-to-b from-blue-50 to-transparent"></div>
                <div class="relative max-w-7xl mx-auto px-6 py-20 text-center">
                    <h1 class="text-5xl font-bold text-slate-900 mb-6">
                        Terapia da Fala<br />
                        <span class="text-blue-600">Engajadora e Eficaz</span>
                    </h1>
                    <p class="text-xl text-slate-600 max-w-2xl mx-auto mb-8">
                        Reduza faltas, aumente o engajamento dos pais e melhore a aderência ao tratamento com nossa plataforma inteligente de fonoaudiologia pediátrica.
                    </p>
                    <div class="flex gap-4 justify-center mb-12">
                        <button class="px-8 py-3 bg-blue-600 text-white rounded-lg font-semibold hover:bg-blue-700 transition-colors">
                            Começar Demonstração
                        </button>
                        <button class="px-8 py-3 bg-white border-2 border-slate-200 text-slate-900 rounded-lg font-semibold hover:border-slate-300 transition-colors">
                            Agendar Reunião
                        </button>
                    </div>

                    <div class="bg-gradient-to-b from-slate-100 to-white rounded-2xl border border-slate-200 p-8 shadow-lg">
                        <div class="flex justify-center gap-8 text-sm">
                            <div class="text-center">
                                <div class="text-2xl font-bold text-slate-900">150+</div>
                                <div class="text-slate-500">Clínicas Ativas</div>
                            </div>
                            <div class="text-center border-l border-slate-200 px-8">
                                <div class="text-2xl font-bold text-slate-900">95%</div>
                                <div class="text-slate-500">Satisfação</div>
                            </div>
                            <div class="text-center border-l border-slate-200 px-8">
                                <div class="text-2xl font-bold text-slate-900">10k+</div>
                                <div class="text-slate-500">Crianças Atendidas</div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>

            {/* Benefits */}
            <div class="max-w-7xl mx-auto px-6 py-20">
                <h2 class="text-3xl font-bold text-center mb-4">Por que SpeechFlow?</h2>
                <p class="text-center text-slate-600 mb-12 max-w-2xl mx-auto">
                    Recursos pensados especificamente para clínicas de terapia da fala pediátrica
                </p>

                <div class="grid md:grid-cols-3 gap-8">
                    <div class="bg-gradient-to-b from-blue-50 to-white border border-blue-100 rounded-xl p-8">
                        <div class="text-4xl mb-4">📊</div>
                        <h3 class="text-lg font-bold text-slate-900 mb-2">Redução de Faltas</h3>
                        <p class="text-slate-600 text-sm">
                            Lembretes automáticos via WhatsApp aumentam taxa de presença em até 40%
                        </p>
                    </div>

                    <div class="bg-gradient-to-b from-purple-50 to-white border border-purple-100 rounded-xl p-8">
                        <div class="text-4xl mb-4">👨‍👩‍👧</div>
                        <h3 class="text-lg font-bold text-slate-900 mb-2">Engajamento Parental</h3>
                        <p class="text-slate-600 text-sm">
                            Dashboard para pais com progresso visual, tarefas em casa e celebração de conquistas
                        </p>
                    </div>

                    <div class="bg-gradient-to-b from-green-50 to-white border border-green-100 rounded-xl p-8">
                        <div class="text-4xl mb-4">📈</div>
                        <h3 class="text-lg font-bold text-slate-900 mb-2">Métricas de Progresso</h3>
                        <p class="text-slate-600 text-sm">
                            Acompanhe aderência, evolução e ROI de cada paciente em tempo real
                        </p>
                    </div>
                </div>
            </div>

            {/* Pricing */}
            <div class="bg-slate-50 py-20">
                <div class="max-w-7xl mx-auto px-6">
                    <h2 class="text-3xl font-bold text-center mb-4">Planos Simples e Diretos</h2>
                    <p class="text-center text-slate-600 mb-12">
                        Sem contratos, sem surpresas. Cancele quando quiser.
                    </p>

                    <div class="grid md:grid-cols-2 gap-8 max-w-3xl mx-auto">
                        {/* Starter */}
                        <div class="bg-white rounded-xl border border-slate-200 p-8">
                            <h3 class="text-xl font-bold mb-2">Starter</h3>
                            <p class="text-slate-600 text-sm mb-6">Para clínicas pequenas</p>
                            <div class="mb-6">
                                <span class="text-4xl font-bold">R$ 499</span>
                                <span class="text-slate-500">/mês</span>
                            </div>
                            <ul class="space-y-3 mb-8 text-sm">
                                <li class="flex gap-2">
                                    <span>✓</span>
                                    <span>Até 50 pacientes</span>
                                </li>
                                <li class="flex gap-2">
                                    <span>✓</span>
                                    <span>Agendamento e lembretes</span>
                                </li>
                                <li class="flex gap-2">
                                    <span>✓</span>
                                    <span>Integração WhatsApp</span>
                                </li>
                                <li class="flex gap-2">
                                    <span>✓</span>
                                    <span>Relatórios básicos</span>
                                </li>
                            </ul>
                            <button class="w-full py-2 border border-slate-300 rounded-lg font-medium hover:bg-slate-50">
                                Começar Agora
                            </button>
                        </div>

                        {/* Professional */}
                        <div class="bg-gradient-to-b from-blue-50 to-white rounded-xl border-2 border-blue-600 p-8 relative">
                            <div class="absolute -top-3 left-8 bg-blue-600 text-white px-3 py-1 rounded-full text-xs font-bold">
                                POPULAR
                            </div>
                            <h3 class="text-xl font-bold mb-2">Professional</h3>
                            <p class="text-slate-600 text-sm mb-6">Para clínicas em crescimento</p>
                            <div class="mb-6">
                                <span class="text-4xl font-bold">R$ 1.299</span>
                                <span class="text-slate-500">/mês</span>
                            </div>
                            <ul class="space-y-3 mb-8 text-sm">
                                <li class="flex gap-2">
                                    <span>✓</span>
                                    <span>Pacientes ilimitados</span>
                                </li>
                                <li class="flex gap-2">
                                    <span>✓</span>
                                    <span>Dashboard parental completo</span>
                                </li>
                                <li class="flex gap-2">
                                    <span>✓</span>
                                    <span>Tarefas e exercícios em casa</span>
                                </li>
                                <li class="flex gap-2">
                                    <span>✓</span>
                                    <span>Relatórios avançados</span>
                                </li>
                                <li class="flex gap-2">
                                    <span>✓</span>
                                    <span>Suporte prioritário</span>
                                </li>
                            </ul>
                            <button class="w-full py-2 bg-blue-600 text-white rounded-lg font-medium hover:bg-blue-700">
                                Começar Agora
                            </button>
                        </div>
                    </div>
                </div>
            </div>

            {/* Footer */}
            <footer class="bg-slate-900 text-white py-12">
                <div class="max-w-7xl mx-auto px-6 text-center">
                    <div class="flex items-center justify-center gap-2 mb-6">
                        <span class="text-2xl">👶</span>
                        <span class="text-xl font-bold">SpeechFlow</span>
                    </div>
                    <p class="text-slate-400 mb-6">
                        Transformando terapia da fala em uma jornada engajadora e eficaz
                    </p>
                    <div class="text-xs text-slate-500">
                        © 2025 SpeechFlow. Todos os direitos reservados.
                    </div>
                </div>
            </footer>
        </div>
    }
}
