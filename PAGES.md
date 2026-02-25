# 📄 Guia das Páginas

## 1️⃣ Landing Page (`/`)

**Objetivo**: Converter visitantes em usuários  
**Template**: Baseado em Stripe/Linear  

### Seções:
- **Hero** (gradient azul-branco)
  - Headline: "Terapia da Fala Engajadora e Eficaz"
  - Subheadline com value prop
  - 2 CTAs (Demo + Reunião)
  - 3 estatísticas

- **Benefits** (3 cards)
  - 📊 Redução de Faltas (40% menos faltas)
  - 👨‍👩‍👧 Engajamento Parental (dashboard dos pais)
  - 📈 Métricas de Progresso (acompanhamento em tempo real)

- **Pricing** (2 planos)
  - **Starter**: R$ 499/mês (até 50 pacientes)
  - **Professional**: R$ 1.299/mês (ilimitado, popular)

- **Footer**
  - Copyright
  - Brand

---

## 2️⃣ Dashboard (`/dashboard`)

**Objetivo**: Overview operacional da clínica  
**Acesso**: Clínicos / Administradores  

### Componentes:

#### Header (Sticky)
- Título da página
- Breadcrumb
- Busca
- Notificações
- Botão "+ Nova Consulta"
- Avatar

#### Sidebar (Fixed)
- Logo SpeechFlow
- Nav Principal (Dashboard, Pacientes, Agenda, Relatórios)
- Nav Clínica (Terapeutas, Configurações)
- User chip (Dra. Ana Silva, Administradora)

#### Content Area:

**4 Metric Cards** (Grid 4 colunas)
- 📊 Taxa de Não-Comparecimento: 8.2% (↓ -2.1%)
- ✓ Taxa de Confirmação: 92% (↑ +5%)
- 👥 Taxa de Engajamento: 78% (↑ +12%)
- 📈 Evolução Média: 7.4/10 (↑ +0.6)

**Main Grid** (2 colunas: 2/3 left, 1/3 right)

**Left Column**:
- Gráfico: "Consultas por Semana" (8 barras)
  - Legenda (Realizadas vs Canceladas)
  - Botões (Mensal/Semanal)
- Próximas Consultas (4 cards)
  - Hora | Avatar | Nome | Procedimento | Status

**Right Column**:
- Resumo Financeiro
  - Receita bruta
  - Despesas
  - Consultas pagas
  - A receber
  - **Lucro líquido** (destaque em verde)
- Pacientes em Risco (3 items)
  - Nome + Motivo (faltas, tarefas zeradas, sem resposta)

---

## 3️⃣ Perfil do Paciente (`/patient/:id`)

**Objetivo**: Detalhe completo do paciente  
**Acesso**: Clínicos  

### Layout: 3 Colunas

#### Left Column (320px):

**Profile Card**
- Avatar grande (MF)
- Nome: Maria Fernanda Costa
- "Paciente desde Jan 2023"
- Status: ✓ Ativo
- Tag: TEA

**Contact Info**
- 📱 Responsável: +55 11 9999-8888
- 👥 Idade: 7 anos
- 📅 Próxima consulta: 26/02/2025

**Engagement Score**
- Grande circle: 8.2/10 (cor gradiente)
- "Excelente engajamento"
- Métricas:
  - ✓ 100% presença
  - ✓ 95% tarefas
  - ✓ 87% vídeos

#### Center Column (Main content):

**Histórico de Presença**
- Gráfico de barras (10 ultimas consultas)
- "100% de presença nos últimos 2 meses"

**Tarefas da Semana**
- Botão "+ Atribuir tarefa"
- 3 cards de tarefas:
  1. ✓ Exercício de pronúncia (verde/completo)
  2. ▶️ Enviar vídeo (amber/em andamento)
  3. ⭐ Jogo interativo (grayslate/não iniciado)

**Notas Clínicas**
- Box azul com observações
- "Maria apresentou melhora significativa..."

#### Right Column:

**Histórico de Consultas** (Timeline)
- 4 items com dot, titulo, data, terapeuta, notas
- Avatar terapeuta
- Status badge

**Próximos Procedimentos**
- 1 card com próxima consulta

---

## 4️⃣ Portal Parental (`/parent/:patient_id`)

**Objetivo**: Engajar responsáveis no progresso  
**Acesso**: Pais/Responsáveis (mobile-first)  
**Breakpoint**: 390px (iPhone SE)  

### Seções:

#### Header (Gradient azul)
- Emoji de saudação (👋)
- "Olá, Mamãe!"
- "Jornada de Maria esta semana"

#### Missão da Semana Card
- Título + Datas
- **Progresso Animado**
  - Número grande: 60%
  - Barra de progresso (0% → 60%, 1s ease-out)
  - "Apenas 2 tarefas faltando! 🎯"

- **Tarefas** (3 cards em stack)
  1. ✓ Exercício de pronúncia (verde/completo)
  2. ▶️ Enviar vídeo (amber/em andamento)
  3. ⭐ Jogo interativo (grayslate/não iniciado)

#### Upload Video Card
- Grande emoji: 🎥
- Headline: "Enviar Vídeo"
- Explicação
- 2 botões:
  - 📱 Abrir câmera (primário)
  - 📁 Escolher arquivo (secundário)

#### Rewards Card
- Headline: "Estrelas de Maria"
- 5 stars em grid:
  - Primeiros 3: ⭐ (com bounce animation)
  - Últimos 2: ⭐ (opacidade 30%)
- "3 de 5 conquistadas esta semana"
- "Faltam 2 para ganhar um prêmio especial! 🎁"

#### Terapeuta Message Card
- Header: "📢 Mensagem da Terapeuta"
- Conteúdo: Quote
- Data: "Hoje às 14:30"

#### CTA Button (Full width)
- "Completar Próxima Tarefa 🚀" (verde)
- Fixado ao rodapé com shadow

---

## 🎨 Design Tokens por Página

### Landing
- Background: white + gradient blue-50
- Primary: blue-600
- Secondary: slate-900 (dark text)
- Spacing: 20px (hero), 16px (cards)

### Dashboard
- Background: slate-50
- Sidebar: slate-900 (dark)
- Cards: white + border-slate-200
- Primary: blue-600
- Accent: green (positivo), red (negativo), amber (warning)

### Patient
- Background: slate-50
- Cards: white
- Timeline: blue dots
- Status: color-coded badges

### Parent (Mobile)
- Background: gradient blue → white
- Cards: white + rounded-3xl
- Primary: blue-600, green-600
- Animations: smooth 150-1000ms

---

## 🔄 Data Flow

```
Landing (/)
  └─ CTA Button → /dashboard (redirect)

Dashboard (/dashboard)
  ├─ Sidebar → navigate
  ├─ Metrics → mock data (create_dashboard_metrics)
  ├─ Appointments → mock data (create_mock_appointments)
  ├─ At Risk → mock data (create_at_risk_patients)
  └─ Click patient → /patient/:id

Patient (/patient/:id)
  ├─ Params: patient_id
  ├─ Data → mock data (create_mock_patients)
  ├─ Task management (mock)
  └─ Clinical notes (mock)

Parent (/parent/:patient_id)
  ├─ Mobile layout
  ├─ Animation state (progress)
  ├─ Task status (mock)
  └─ CTA → action (mock)
```

---

## 🎯 Estados & Transições

### Loading States
- Skeleton screens (shimmer animation)
- Badges com opacity

### Hover States
- Botões: lighter shade + shadow
- Cards: border color change + shadow increase
- Links: underline + color change

### Active States
- Nav items: bg-blue-600
- Buttons: darker shade
- Links: color-blue-600

### Error States
- Red badges / inputs
- Error messages (optional)

### Success States
- Green badges
- Checkmarks
- Confirmation animations

---

## 📱 Responsividade

### Desktop (1200px+)
- 4 column grid (metrics)
- 3 column layout (patient detail)
- Full sidebar visible

### Tablet (768px - 1199px)
- 2 column grid (metrics)
- 2 column layout
- Sidebar colapsible

### Mobile (390px - 767px)
- 1 column (full width)
- Stack layout
- Bottom nav (optional)
- Sidebar hidden

**Parent Portal**: Fixed 390px (mobile frame)

---

## ✨ Microinterações

1. **Button hover**: Scale slight + shadow
2. **Card hover**: Border color + bg shift
3. **Progress bar**: Animation 1s ease-out
4. **Stars**: Bounce animation
5. **Transition**: 150ms smooth by default
6. **Focus**: Ring-2 blue outline
7. **Status badges**: Contextual colors
8. **Charts**: Opacity hover

---

**Total de Páginas**: 4  
**Total de Componentes Únicos**: 10+  
**Total de Mock Data Structs**: 4  
**Total de Rotas**: 5+  

Tudo pronto para ir ao ar! 🚀
