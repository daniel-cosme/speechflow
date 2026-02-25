use leptos::*;
use leptos::prelude::*;
use crate::components::{MetricCard, Chart, Card, CardHeader, CardBody, StatusBadge};
use crate::mock::data::*;

#[component]
pub fn DashboardPage() -> impl IntoView {
    let metrics = create_dashboard_metrics();
    let appointments = create_mock_appointments();
    let at_risk_patients = create_at_risk_patients();
    let risk_count = at_risk_patients.len();

    view! {
        <div class="p-8 ml-60 space-y-6">
            {/* Metrics Row */}
            <div class="grid grid-cols-4 gap-4">
                <MetricCard 
                    title="Taxa de Não-Comparecimento".to_string()
                    value="8.2%".to_string()
                    label="Este mês".to_string()
                    icon="📊".to_string()
                    delta=Some("↓ -2.1% vs mês anterior".to_string())
                    color="blue".to_string()
                />
                <MetricCard 
                    title="Taxa de Confirmação".to_string()
                    value="92%".to_string()
                    label="Confirmadas".to_string()
                    icon="✓".to_string()
                    delta=Some("↑ +5% vs mês anterior".to_string())
                    color="green".to_string()
                />
                <MetricCard 
                    title="Taxa de Engajamento".to_string()
                    value="78%".to_string()
                    label="Pais ativos".to_string()
                    icon="👥".to_string()
                    delta=Some("↑ +12% vs semana anterior".to_string())
                    color="purple".to_string()
                />
                <MetricCard 
                    title="Evolução Média".to_string()
                    value="7.4/10".to_string()
                    label="Score de progresso".to_string()
                    icon="📈".to_string()
                    delta=Some("↑ +0.6 pontos".to_string())
                    color="amber".to_string()
                />
            </div>

            {/* Main Grid */}
            <div class="grid grid-cols-3 gap-6">
                {/* Left Column - Larger */}
                <div class="col-span-2 space-y-6">
                    {/* Chart */}
                    <Card>
                        <CardHeader>
                            <div class="flex justify-between items-start">
                                <div>
                                    <h3 class="text-base font-bold text-slate-900">Consultas por Semana</h3>
                                    <p class="text-xs text-slate-500 mt-1">Últimas 8 semanas</p>
                                </div>
                                <div class="flex gap-2">
                                    <button class="px-3 py-1 bg-white border border-slate-200 rounded text-xs font-medium hover:bg-slate-50">Mensal</button>
                                    <button class="px-3 py-1 bg-blue-600 text-white rounded text-xs font-medium">Semanal</button>
                                </div>
                            </div>
                        </CardHeader>
                        <CardBody>
                            <Chart />
                        </CardBody>
                    </Card>

                    {/* Upcoming Appointments */}
                    <Card>
                        <CardHeader>
                            <div class="flex justify-between items-start">
                                <div>
                                    <h3 class="text-base font-bold text-slate-900">Próximas Consultas</h3>
                                    <p class="text-xs text-slate-500 mt-1">Hoje - Seg, 24 de Fevereiro</p>
                                </div>
                                <button class="text-blue-600 hover:text-blue-700 text-xs font-medium">Ver agenda →</button>
                            </div>
                        </CardHeader>
                        <CardBody>
                            <div class="space-y-3">
                                {appointments.into_iter().map(|appt| view! {
                                    <div class="flex items-center gap-3 p-3 bg-slate-50 rounded-lg border border-slate-200 hover:border-blue-300 hover:bg-blue-50 cursor-pointer transition-all">
                                        <div class="text-xs font-mono text-slate-500 min-w-12">{appt.time}</div>
                                        <div class="w-8 h-8 rounded-full bg-blue-600 text-white flex items-center justify-center text-xs font-bold">
                                            {appt.patient_initials}
                                        </div>
                                        <div class="flex-1">
                                            <div class="text-sm font-semibold text-slate-800">{appt.patient_name}</div>
                                            <div class="text-xs text-slate-500">{appt.procedure}</div>
                                        </div>
                                        <StatusBadge 
                                            status={appt.status.clone()}
                                            icon="✓".to_string()
                                        />
                                    </div>
                                }).collect::<Vec<_>>()}
                            </div>
                        </CardBody>
                    </Card>
                </div>

                {/* Right Column */}
                <div class="space-y-6">
                    {/* Performance Summary */}
                    <Card>
                        <CardHeader>
                            <h3 class="text-base font-bold text-slate-900">Resumo de Performance</h3>
                            <p class="text-xs text-slate-500 mt-1">Fevereiro 2025</p>
                        </CardHeader>
                        <CardBody>
                            <div class="space-y-3 text-sm">
                                <div class="flex justify-between pb-3 border-b border-slate-100">
                                    <span class="text-slate-600">Consultas realizadas</span>
                                    <span class="font-semibold text-slate-900">38</span>
                                </div>
                                <div class="flex justify-between pb-3 border-b border-slate-100">
                                    <span class="text-slate-600">Canceladas</span>
                                    <span class="font-semibold text-red-500">3</span>
                                </div>
                                <div class="flex justify-between pb-3 border-b border-slate-100">
                                    <span class="text-slate-600">Faltaram</span>
                                    <span class="font-semibold text-amber-500">2</span>
                                </div>
                                <div class="flex justify-between pt-2 border-t border-slate-200">
                                    <span class="font-semibold text-slate-900">Taxa de Realização</span>
                                    <span class="font-bold text-green-600">93%</span>
                                </div>
                            </div>
                        </CardBody>
                    </Card>

                    {/* Patients at Risk */}
                    <Card>
                        <CardHeader>
                            <h3 class="text-base font-bold text-slate-900">Crianças em Risco</h3>
                            <p class="text-xs text-slate-500 mt-1">{risk_count} pacientes</p>
                        </CardHeader>
                        <CardBody>
                            <div class="space-y-2">
                                {at_risk_patients.into_iter().map(|patient| view! {
                                    <div class="flex items-center gap-2 p-2 bg-red-50 rounded border border-red-100 text-xs">
                                        <span class="text-lg">⚠️</span>
                                        <div class="flex-1">
                                            <div class="font-semibold text-red-900">{patient.name}</div>
                                            <div class="text-red-700">{patient.reason}</div>
                                        </div>
                                    </div>
                                }).collect::<Vec<_>>()}
                            </div>
                        </CardBody>
                    </Card>
                </div>
            </div>
        </div>
    }
}
