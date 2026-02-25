use leptos::*;
use leptos::prelude::*;
use crate::components::{Card, CardHeader, CardBody};

#[component]
pub fn ParentPage() -> impl IntoView {
    let (animation_state, set_animation_state) = create_signal(false);

    create_effect(move |_| {
        set_animation_state.set(true);
    });

    view! {
        <div class="min-h-screen bg-gradient-to-b from-blue-50 to-white">
            {/* Mobile-First Header */}
            <div class="bg-gradient-to-r from-blue-600 to-blue-700 text-white p-6">
                <div class="max-w-md mx-auto">
                    <div class="text-center mb-2">
                        <div class="text-4xl mb-2">👋</div>
                        <h1 class="text-2xl font-bold">Olá, Mamãe!</h1>
                        <p class="text-blue-100 mt-1">Jornada de Maria esta semana</p>
                    </div>
                </div>
            </div>

            <div class="max-w-md mx-auto px-4 py-6 space-y-6">
                {/* Progress Card */}
                <Card class="rounded-3xl overflow-hidden shadow-lg".to_string()>
                    <CardBody>
                        <div class="text-center mb-6">
                            <h2 class="text-lg font-bold text-slate-900">Missão da Semana</h2>
                            <p class="text-sm text-slate-500 mt-1">Seg 24 - Sex 28 de Fevereiro</p>
                        </div>

                        {/* Progress Bar */}
                        <div class="mb-4">
                            <div class="text-center mb-3">
                                <span class="text-3xl font-bold text-blue-600">60%</span>
                                <p class="text-xs text-slate-500">Concluído</p>
                            </div>
                            <div class="w-full bg-slate-200 rounded-full h-3 overflow-hidden">
                                <div 
                                    class={format!(
                                        "bg-gradient-to-r from-green-400 to-blue-600 h-full rounded-full transition-all duration-1000 ease-out {}",
                                        if animation_state.get() { "w-3/5" } else { "w-0" }
                                    )}
                                ></div>
                            </div>
                        </div>

                        <p class="text-center text-sm text-slate-600 mb-6">
                            Apenas 2 tarefas faltando! 🎯
                        </p>

                        {/* Tasks */}
                        <div class="space-y-3">
                            <div class="bg-green-50 border-l-4 border-green-500 p-4 rounded">
                                <div class="flex items-start gap-3">
                                    <span class="text-2xl">✓</span>
                                    <div class="flex-1">
                                        <p class="font-semibold text-slate-900 text-sm">Exercício de pronúncia</p>
                                        <p class="text-xs text-slate-500 mt-1">5 min \u{2022} Segunda-feira</p>
                                    </div>
                                </div>
                            </div>

                            <div class="bg-amber-50 border-l-4 border-amber-500 p-4 rounded">
                                <div class="flex items-start gap-3">
                                    <span class="text-2xl">▶️</span>
                                    <div class="flex-1">
                                        <p class="font-semibold text-slate-900 text-sm">Enviar vídeo</p>
                                        <p class="text-xs text-slate-500 mt-1">Mostrando os exercícios \u{2022} Hoje</p>
                                    </div>
                                </div>
                            </div>

                            <div class="bg-slate-50 border-l-4 border-slate-300 p-4 rounded">
                                <div class="flex items-start gap-3">
                                    <span class="text-2xl">⭐</span>
                                    <div class="flex-1">
                                        <p class="font-semibold text-slate-900 text-sm">Jogo interativo</p>
                                        <p class="text-xs text-slate-500 mt-1">10 min \u{2022} Quinta-feira</p>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </CardBody>
                </Card>

                {/* Upload Video Card */}
                <Card class="rounded-3xl overflow-hidden shadow-lg".to_string()>
                    <CardBody>
                        <div class="text-center">
                            <div class="text-5xl mb-4">🎥</div>
                            <h3 class="text-lg font-bold text-slate-900 mb-2">Enviar Vídeo</h3>
                            <p class="text-sm text-slate-600 mb-6">
                                Mostre para a gente como está indo! Isso ajuda muito no progresso de Maria.
                            </p>
                            <button class="w-full py-3 bg-blue-600 text-white rounded-xl font-semibold hover:bg-blue-700 transition-colors mb-3">
                                📱 Abrir câmera
                            </button>
                            <button class="w-full py-2 bg-white border-2 border-slate-200 text-slate-700 rounded-xl font-medium hover:border-slate-300">
                                📁 Escolher arquivo
                            </button>
                        </div>
                    </CardBody>
                </Card>

                {/* Rewards Card */}
                <Card class="rounded-3xl overflow-hidden shadow-lg".to_string()>
                    <CardBody>
                        <div class="text-center">
                            <h3 class="text-lg font-bold text-slate-900 mb-4">Estrelas de Maria</h3>
                            <div class="flex justify-center gap-3 mb-6">
                                {(0..5).map(|i| {
                                    view! {
                                        <div class={format!(
                                            "text-4xl transition-transform hover:scale-110 cursor-pointer {}",
                                            if i < 3 { "animate-bounce" } else { "opacity-30" }
                                        )}>
                                            ⭐
                                        </div>
                                    }
                                }).collect::<Vec<_>>()}
                            </div>
                            <p class="text-sm text-slate-600">
                                <strong>3 de 5</strong> estrelas conquistadas esta semana!
                            </p>
                            <p class="text-xs text-amber-600 mt-3 font-semibold">
                                Faltam 2 para ganhar um prêmio especial! 🎁
                            </p>
                        </div>
                    </CardBody>
                </Card>

                {/* Parent Message Card */}
                <Card class="rounded-3xl overflow-hidden shadow-lg".to_string()>
                    <CardBody>
                        <div class="bg-blue-50 border-l-4 border-blue-500 p-4 rounded">
                            <p class="text-sm font-semibold text-slate-900 mb-2">📢 Mensagem da Terapeuta</p>
                            <p class="text-sm text-slate-700">
                                "Maria está evoluindo muito bem! A pronúncia melhorou bastante. Continue com os exercícios em casa. Adorei receber os vídeos!" \u{2014} Dra. Terapia
                            </p>
                            <p class="text-xs text-slate-500 mt-3">Hoje às 14:30</p>
                        </div>
                    </CardBody>
                </Card>

                {/* CTA */}
                <div class="text-center pb-8">
                    <button class="w-full py-4 bg-green-600 text-white rounded-xl font-bold hover:bg-green-700 transition-colors shadow-lg">
                        Completar Próxima Tarefa 🚀
                    </button>
                </div>
            </div>
        </div>
    }
}
