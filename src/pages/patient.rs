use leptos::*;
use leptos::prelude::*;
use leptos_router::*;
use crate::components::{Card, CardHeader, CardBody, StatusBadge};

#[component]
pub fn PatientPage() -> impl IntoView {
    let params = use_params();
    let patient_id = move || params.get().ok().and_then(|p| p.id).unwrap_or_default();

    view! {
        <div class="p-8 ml-60 space-y-6">
            <div class="grid grid-cols-3 gap-6">
                {/* Left Column - Profile */}
                <div class="space-y-6">
                    {/* Patient Card */}
                    <Card>
                        <CardBody>
                            <div class="text-center pb-6">
                                <div class="w-16 h-16 rounded-full bg-blue-600 text-white flex items-center justify-center text-2xl font-bold mx-auto mb-4">
                                    MF
                                </div>
                                <h2 class="text-xl font-bold text-slate-900">Maria Fernanda Costa</h2>
                                <p class="text-sm text-slate-500 mt-1">Paciente desde Jan 2023</p>
                                <div class="flex justify-center gap-2 mt-4">
                                    <span class="px-3 py-1 bg-green-100 text-green-600 text-xs font-semibold rounded-full">✓ Ativo</span>
                                    <span class="px-3 py-1 bg-blue-100 text-blue-600 text-xs font-semibold rounded-full">TEA</span>
                                </div>
                            </div>
                        </CardBody>
                    </Card>

                    {/* Contact Info */}
                    <Card>
                        <CardHeader>
                            <h3 class="text-base font-bold text-slate-900">Contato</h3>
                        </CardHeader>
                        <CardBody>
                            <div class="space-y-3 text-sm">
                                <div class="flex justify-between pb-3 border-b border-slate-100">
                                    <span class="text-slate-600">📱 Responsável</span>
                                    <span class="font-medium text-slate-900">+55 11 99999-8888</span>
                                </div>
                                <div class="flex justify-between pb-3 border-b border-slate-100">
                                    <span class="text-slate-600">👥 Idade</span>
                                    <span class="font-medium text-slate-900">7 anos</span>
                                </div>
                                <div class="flex justify-between">
                                    <span class="text-slate-600">📅 Próxima consulta</span>
                                    <span class="font-medium text-blue-600">26/02/2025</span>
                                </div>
                            </div>
                        </CardBody>
                    </Card>

                    {/* Engagement Score */}
                    <Card>
                        <CardHeader>
                            <h3 class="text-base font-bold text-slate-900">Score de Engajamento</h3>
                        </CardHeader>
                        <CardBody>
                            <div class="text-center">
                                <div class="inline-flex items-center justify-center w-24 h-24 rounded-full bg-gradient-to-br from-green-100 to-blue-100 mb-4">
                                    <span class="text-4xl font-bold text-green-600">8.2</span>
                                </div>
                                <p class="text-xs text-slate-500">Excelente engajamento</p>
                                <div class="mt-3 text-xs">
                                    <p class="text-slate-600">✓ 100% presença</p>
                                    <p class="text-slate-600">✓ 95% tarefas completas</p>
                                    <p class="text-slate-600">✓ 87% vídeos enviados</p>
                                </div>
                            </div>
                        </CardBody>
                    </Card>
                </div>

                {/* Right Column - Main Content */}
                <div class="col-span-2 space-y-6">
                    {/* Attendance Visualization */}
                    <Card>
                        <CardHeader>
                            <h3 class="text-base font-bold text-slate-900">Histórico de Presença</h3>
                            <p class="text-xs text-slate-500 mt-1">Últimas 10 consultas</p>
                        </CardHeader>
                        <CardBody>
                            <div class="flex gap-2 items-end h-32">
                                {(0..10).map(|i| {
                                    let heights = vec![70, 85, 100, 75, 90, 100, 80, 95, 100, 100];
                                    let h = heights[i % heights.len()];
                                    view! {
                                        <div class="flex-1 bg-green-500 rounded-t opacity-80 hover:opacity-100 cursor-pointer transition-opacity" style={format!("height: {}%", h)}></div>
                                    }
                                }).collect::<Vec<_>>()}
                            </div>
                            <div class="text-center mt-4 text-sm text-slate-600">
                                <span class="font-semibold text-green-600">100% de presença</span> nos últimos 2 meses
                            </div>
                        </CardBody>
                    </Card>

                    {/* Weekly Tasks */}
                    <Card>
                        <CardHeader>
                            <div class="flex justify-between items-start">
                                <div>
                                    <h3 class="text-base font-bold text-slate-900">Tarefas da Semana</h3>
                                    <p class="text-xs text-slate-500 mt-1">Exercícios em casa</p>
                                </div>
                                <button class="px-3 py-1 bg-blue-600 text-white text-xs font-medium rounded hover:bg-blue-700">
                                    + Atribuir tarefa
                                </button>
                            </div>
                        </CardHeader>
                        <CardBody>
                            <div class="space-y-3">
                                <div class="flex items-center gap-3 p-3 bg-green-50 rounded-lg border border-green-200">
                                    <span class="text-lg">✓</span>
                                    <div class="flex-1">
                                        <div class="text-sm font-semibold text-slate-800">Exercício de pronúncia - Sons vocálicos</div>
                                        <div class="text-xs text-slate-500 mt-1">📅 Seg-Sex \u{2022} 10 min/dia</div>
                                    </div>
                                    <span class="text-xs font-semibold text-green-600">Completo</span>
                                </div>

                                <div class="flex items-center gap-3 p-3 bg-slate-50 rounded-lg border border-slate-200">
                                    <span class="text-lg">▶️</span>
                                    <div class="flex-1">
                                        <div class="text-sm font-semibold text-slate-800">Enviar vídeo realizando exercício</div>
                                        <div class="text-xs text-slate-500 mt-1">📅 Ter \u{2022} Upload até 17h</div>
                                    </div>
                                    <span class="text-xs font-semibold text-amber-600">Em Andamento</span>
                                </div>

                                <div class="flex items-center gap-3 p-3 bg-slate-50 rounded-lg border border-slate-200">
                                    <span class="text-lg">⭐</span>
                                    <div class="flex-1">
                                        <div class="text-sm font-semibold text-slate-800">Jogo interativo de linguagem</div>
                                        <div class="text-xs text-slate-500 mt-1">📅 Qua \u{2022} App SpeechFlow Games</div>
                                    </div>
                                    <span class="text-xs font-semibold text-slate-500">Não iniciado</span>
                                </div>
                            </div>
                        </CardBody>
                    </Card>

                    {/* Session Notes */}
                    <Card>
                        <CardHeader>
                            <h3 class="text-base font-bold text-slate-900">Notas da Última Consulta</h3>
                            <p class="text-xs text-slate-500 mt-1">22/02/2025</p>
                        </CardHeader>
                        <CardBody>
                            <div class="bg-blue-50 border-l-4 border-blue-500 p-4 rounded text-sm text-slate-700">
                                <p class="mb-2">
                                    <strong>Progresso:</strong> Maria apresentou melhora significativa na pronúncia de fricativas. Sons [s] e [z] agora produzidos com precisão em 80% dos casos.
                                </p>
                                <p class="mb-2">
                                    <strong>Recomendações:</strong> Continuar com exercícios de consciência fonológica. Incluir jogos de sopro para trabalhar ar expiratório.
                                </p>
                                <p>
                                    <strong>Próxima sessão:</strong> Foco em consoantes oclusivas e início de palavras multissílabas.
                                </p>
                            </div>
                        </CardBody>
                    </Card>
                </div>
            </div>
        </div>
    }
}
