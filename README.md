# SpeechFlow — Terapia da Fala Pediátrica SaaS

Um MVP visualmente impressionante de SaaS para clínicas de terapia da fala pediátrica focado em autismo (TEA). Reduz faltas, aumenta engajamento parental e melhora aderência ao tratamento.

## 🎯 Features

- **Dashboard para Clínicas**: Métricas de não-comparecimento, confirmação, engajamento e evolução
- **Perfil de Paciente**: Histórico de presença, tarefas semanais e notas clínicas
- **Portal Parental (Mobile)**: Interface mobile-first com missões, progresso, envio de vídeos e sistema de estrelas
- **Landing Page**: Hero com estatísticas, benefits, pricing e CTA
- **Design Premium**: Inspirado em Stripe/Linear/Vercel, com cores suaves (azul, roxo, verde) e microinterações

## 🛠️ Tech Stack

- **Leptos** 0.6 - Framework Rust para SSR + Client-side
- **Tailwind CSS** - Utility-first styling
- **Tokio** - Async runtime
- **Serde** - Serialization
- **TypeScript-ready** - Estrutura modular em Rust

## 📁 Estrutura do Projeto

```
src/
├── main.rs              # Entry point
├── app.rs              # Router e layout principal
├── components/         # Componentes reutilizáveis
│   ├── mod.rs
│   ├── layout.rs       # AppLayout, Sidebar, Header
│   ├── metric_card.rs  # Card de métrica
│   ├── chart.rs        # Gráfico simples
│   ├── task_card.rs    # Card de tarefa
│   ├── button.rs       # Botões (Primary, Secondary, Ghost)
│   ├── card.rs         # Card base
│   └── badge.rs        # Status badges e tags
├── pages/              # Páginas
│   ├── landing.rs      # Landing page
│   ├── dashboard.rs    # Dashboard da clínica
│   ├── patient.rs      # Perfil do paciente
│   └── parent.rs       # Portal parental (mobile)
└── mock/               # Dados mockados
    └── data.rs         # Estruturas e mock data

input.css               # Tailwind CSS customizado
tailwind.config.js      # Configuração Tailwind
index.html             # HTML template
Cargo.toml             # Dependências Rust
```

## 🚀 Como Rodar Localmente

### Pré-requisitos

- Rust 1.70+
- Node.js 18+
- npm ou cargo-watch

### Instalação

```bash
# Clone o repositório
cd leptos

# Instale as dependências
npm install -D tailwindcss

# Build do CSS (observe mudanças)
npx tailwindcss -i input.css -o style.css --watch

# Em outro terminal, rode o servidor
cargo run --features ssr
```

Acesse `http://localhost:3000`

### Build para Produção

```bash
# Build completo
cargo build --release --features ssr

# Build do CSS
npx tailwindcss -i input.css -o style.css --minify
```

## 🎨 Paleta de Cores

- **Primária**: Azul soft (`#2563EB`)
- **Secundária**: Roxo claro (`#A855F7`)
- **Sucesso**: Verde (`#22C55E`)
- **Fundo**: Branco + sections sutis cinza
- **Texto**: Slate 900/800 para dark text, Slate 500 para subtle

## 📱 Páginas

### 1. Landing (`/`)
- Hero section com headline
- 3 cards de benefícios
- Pricing com 2 planos
- Footer

### 2. Dashboard (`/dashboard`)
- 4 metric cards (taxa não-comparecimento, confirmação, engajamento, evolução)
- Gráfico de consultas por semana
- Lista de próximas consultas
- Resumo de performance
- Pacientes em risco

### 3. Perfil do Paciente (`/patient/:id`)
- Card de perfil com avatar e status
- Contato e score de engajamento
- Histórico de presença (visualização)
- Tarefas da semana
- Notas clínicas

### 4. Portal Parental (`/parent/:patient_id`)
- Mobile-first (390px)
- Missão da semana com progresso animado
- Envio de vídeos
- Sistema de estrelas com animação
- Mensagens da terapeuta
- CTA para próxima tarefa

## 🔧 Componentes Disponíveis

```rust
// Layout
<AppLayout><DashboardPage /></AppLayout>

// Cards
<MetricCard title="..." value="..." label="..." icon="..." delta=Some("...") color="blue" />
<Card><CardHeader>...</CardHeader><CardBody>...</CardBody></Card>

// Buttons
<PrimaryButton>Texto</PrimaryButton>
<SecondaryButton>Texto</SecondaryButton>
<GhostButton>Texto</GhostButton>

// Badges
<StatusBadge status="confirmed" icon="✓" />
<Tag tag="TEA" color="blue" />

// Chart
<Chart />
```

## 📊 Mock Data

Todos os dados estão em `src/mock/data.rs`:

- `create_dashboard_metrics()` - Métricas do dashboard
- `create_mock_appointments()` - Agendamentos
- `create_at_risk_patients()` - Pacientes em risco
- `create_mock_patients()` - Detalhes de pacientes

## 🎬 Microinterações

- **Hover effects** em botões e cards
- **Animação de progresso** no portal parental
- **Transições suaves** (150ms default)
- **Focus states** em inputs
- **Badge animations** (bounce nas estrelas)

## 📦 Deployment

### Vercel (SSR)
```bash
# vercel.json
{
  "buildCommand": "cargo build --release --features ssr && npx tailwindcss -i input.css -o style.css --minify",
  "outputDirectory": "./dist"
}
```

### Docker
```dockerfile
FROM rust:1.70
WORKDIR /app
COPY . .
RUN cargo build --release --features ssr
CMD ["./target/release/speech_therapy_saas"]
```

## 🎯 Próximos Passos (Quando houver Backend)

- [ ] Integração com API real
- [ ] Authentication (OAuth)
- [ ] WebSocket para notificações em tempo real
- [ ] Upload de vídeos S3
- [ ] Integração WhatsApp API
- [ ] Database (PostgreSQL)
- [ ] Relatórios PDF

## 📄 Licença

MIT - Libre para uso comercial

## 🤝 Support

Para questões, abra uma issue no repositório ou contate o time de desenvolvimento.

---

**SpeechFlow**: Transformando terapia da fala em uma jornada engajadora e eficaz. 👶💙
