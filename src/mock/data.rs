use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DashboardMetric {
    pub title: String,
    pub value: String,
    pub label: String,
    pub delta: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Appointment {
    pub id: String,
    pub patient_name: String,
    pub patient_initials: String,
    pub time: String,
    pub procedure: String,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Patient {
    pub id: String,
    pub name: String,
    pub age: u8,
    pub diagnosis: String,
    pub engagement_score: f32,
    pub attendance_rate: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AtRiskPatient {
    pub name: String,
    pub reason: String,
}

pub fn create_dashboard_metrics() -> Vec<DashboardMetric> {
    vec![
        DashboardMetric {
            title: "Taxa de Não-Comparecimento".to_string(),
            value: "8.2%".to_string(),
            label: "Este mês".to_string(),
            delta: "↓ -2.1% vs mês anterior".to_string(),
        },
        DashboardMetric {
            title: "Taxa de Confirmação".to_string(),
            value: "92%".to_string(),
            label: "Confirmadas".to_string(),
            delta: "↑ +5% vs mês anterior".to_string(),
        },
        DashboardMetric {
            title: "Taxa de Engajamento".to_string(),
            value: "78%".to_string(),
            label: "Pais ativos".to_string(),
            delta: "↑ +12% vs semana anterior".to_string(),
        },
        DashboardMetric {
            title: "Evolução Média".to_string(),
            value: "7.4/10".to_string(),
            label: "Score de progresso".to_string(),
            delta: "↑ +0.6 pontos".to_string(),
        },
    ]
}

pub fn create_mock_appointments() -> Vec<Appointment> {
    vec![
        Appointment {
            id: "1".to_string(),
            patient_name: "Maria Fernanda Costa".to_string(),
            patient_initials: "MF".to_string(),
            time: "08:00".to_string(),
            procedure: "👶 Avaliação de Linguagem \u{2022} 45 min".to_string(),
            status: "confirmed".to_string(),
        },
        Appointment {
            id: "2".to_string(),
            patient_name: "João Silva Mendes".to_string(),
            patient_initials: "JS".to_string(),
            time: "09:30".to_string(),
            procedure: "🗣️ Terapia de Fala \u{2022} 50 min".to_string(),
            status: "pending".to_string(),
        },
        Appointment {
            id: "3".to_string(),
            patient_name: "Ana Clara Rodrigues".to_string(),
            patient_initials: "AC".to_string(),
            time: "11:00".to_string(),
            procedure: "👂 Avaliação Auditiva \u{2022} 30 min".to_string(),
            status: "confirmed".to_string(),
        },
        Appointment {
            id: "4".to_string(),
            patient_name: "Pedro Lima Santos".to_string(),
            patient_initials: "PL".to_string(),
            time: "14:30".to_string(),
            procedure: "📱 Terapia com App \u{2022} 40 min".to_string(),
            status: "new".to_string(),
        },
    ]
}

pub fn create_at_risk_patients() -> Vec<AtRiskPatient> {
    vec![
        AtRiskPatient {
            name: "Lucas Oliveira".to_string(),
            reason: "2 faltas consecutivas".to_string(),
        },
        AtRiskPatient {
            name: "Sofia Santos".to_string(),
            reason: "0% de tarefas em casa".to_string(),
        },
        AtRiskPatient {
            name: "Gabriel Costa".to_string(),
            reason: "Sem resposta aos lembretes".to_string(),
        },
    ]
}

pub fn create_mock_patients() -> Vec<Patient> {
    vec![
        Patient {
            id: "1".to_string(),
            name: "Maria Fernanda Costa".to_string(),
            age: 7,
            diagnosis: "TEA Leve".to_string(),
            engagement_score: 8.2,
            attendance_rate: 100.0,
        },
        Patient {
            id: "2".to_string(),
            name: "João Silva Mendes".to_string(),
            age: 5,
            diagnosis: "Atraso de Linguagem".to_string(),
            engagement_score: 7.5,
            attendance_rate: 92.0,
        },
        Patient {
            id: "3".to_string(),
            name: "Ana Clara Rodrigues".to_string(),
            age: 8,
            diagnosis: "Dislalia".to_string(),
            engagement_score: 7.9,
            attendance_rate: 95.0,
        },
    ]
}
