# 🎨 Visual Overview - SpeechFlow

## 🎯 Brand Identity

```
╔════════════════════════════════════════╗
║                                        ║
║     👶  SpeechFlow  💙                 ║
║                                        ║
║   Terapia da Fala Pediátrica SaaS     ║
║                                        ║
║   Premium | Modern | Healthcare       ║
║                                        ║
╚════════════════════════════════════════╝
```

**Slogan**: "Transformando terapia da fala em uma jornada engajadora e eficaz"

---

## 🎬 Pages Visual Layout

### 1. LANDING PAGE (/)

```
┌─────────────────────────────────────┐
│  📊 Hero Section                    │
│  ┌───────────────────────────────┐  │
│  │  Terapia da Fala              │  │
│  │  ENGAJADORA E EFICAZ          │  │
│  │                               │  │
│  │  Reduz faltas, aumenta        │  │
│  │  engajamento dos pais         │  │
│  │                               │  │
│  │  [Começar Demo] [Agendar]    │  │
│  │                               │  │
│  │  150+ | 95% | 10k+            │  │
│  └───────────────────────────────┘  │
└─────────────────────────────────────┘

┌─────────────────────────────────────┐
│  Benefits (3 Cards)                 │
│  ┌────────┐ ┌────────┐ ┌────────┐   │
│  │ 📊     │ │ 👥     │ │ 📈     │   │
│  │Redução │ │Engajam │ │Métricas│   │
│  │de Faltas│ │Parental│ │Progresso│  │
│  └────────┘ └────────┘ └────────┘   │
└─────────────────────────────────────┘

┌─────────────────────────────────────┐
│  Pricing (2 Plans)                  │
│  ┌──────────────┐ ┌──────────────┐  │
│  │ Starter      │ │Professional* │  │
│  │ R$ 499/mês   │ │ R$ 1.299/mês │  │
│  │ 50 pacientes │ │ Ilimitados   │  │
│  └──────────────┘ └──────────────┘  │
└─────────────────────────────────────┘

┌─────────────────────────────────────┐
│  Footer                             │
│  © 2025 SpeechFlow                  │
└─────────────────────────────────────┘
```

**Colores**: Gradiente azul-branco, CTAs em azul e roxo

---

### 2. DASHBOARD (/dashboard)

```
┌────────────────────────────────────────────────────────────────┐
│ Sidebar (Fixed)                    │ DASHBOARD          🔔 ⚙️  │
│ 👶 SpeechFlow                      │                            │
│                                    │ Seg, 22 Fev 2025           │
│ 📊 Dashboard (active)              │                            │
│ 👥 Pacientes                       ├──────────────────────────┤
│ 📅 Agenda                          │ Metrics (4 Cards - Grid)  │
│ ⚙️ Config                          │ ┌────┐┌────┐┌────┐┌────┐ │
│                                    │ │8.2%││92% ││78% ││7.4  │ │
│                                    │ │    ││    ││    ││    │ │
│ Dra. Ana Silva                     │ └────┘└────┘└────┘└────┘ │
│ Administradora                     ├──────────────────────────┤
│                                    │ Chart                Right │
│                                    │ ┌────────┐    ┌────────┐  │
│                                    │ │        │    │Summary │  │
│                                    │ │ /  /\  │    │- Receita│  │
│                                    │ │/ \/  \ │    │- Despesa│  │
│                                    │ │        │    │- Lucro │  │
│                                    │ │ WEEKS  │    │        │  │
│                                    │ └────────┘    │4 At-Risk│  │
│                                    │               │Patients│  │
│                                    │ Upcoming Appts│        │  │
│                                    │ 08:00 MF 👶   └────────┘  │
│                                    │ 09:30 JS 👶                │
│                                    │ 11:00 AC 👶                │
└────────────────────────────────────────────────────────────────┘
```

**Layout**: 3-col (Sidebar + Header + Content)  
**Cores**: Dark sidebar, white content area

---

### 3. PATIENT PROFILE (/patient/:id)

```
┌──────────────────────────────────────────────────────────────┐
│ Sidebar │ Header                                              │
├─────────┼──────────────────────────────────────────────────┤
│ Profile │  LEFT PANEL          │  CENTER           │  RIGHT  │
│         │  ┌─────────────┐     │  ┌──────────────┐ │  ┌────┐ │
│  Avatar │  │  MF Avatar  │     │  │ Attendance   │ │  │T  │ │
│  Score  │  │   Profile   │     │  │ Chart (10)   │ │  │i  │ │
│         │  │   Status ✓  │     │  └──────────────┘ │  │m  │ │
│ Contact │  │   Tags: TEA │     │  ┌──────────────┐ │  │e  │ │
│         │  └─────────────┘     │  │ Weekly Tasks │ │  │l  │ │
│ Engage  │  ┌─────────────┐     │  │ ✓ Exercise   │ │  │i  │ │
│ Score   │  │  8.2 / 10   │     │  │ ▶️ Video     │ │  │n  │ │
│         │  │ Excelente   │     │  │ ⭐ Game      │ │  │e  │ │
│ Engagem │  └─────────────┘     │  └──────────────┘ │  └────┘ │
│ent Card │  ┌─────────────┐     │  ┌──────────────┐ │         │
│         │  │   Contato   │     │  │ Clinical     │ │  More   │
│         │  │ +55 11 99.. │     │  │ Notes        │ │  Content│
│         │  │ 7 years old │     │  │              │ │         │
│         │  │ Next: 26/02 │     │  │ "Melhorou    │ │         │
│         │  └─────────────┘     │  │  muito..."   │ │         │
│         │                       │  └──────────────┘ │         │
└─────────┴───────────────────────┴──────────────────┴─────────┘
```

**Layout**: 3 colunas (Left: 20%, Center: 50%, Right: 30%)

---

### 4. PARENT PORTAL (/parent/:patient_id) - MOBILE

```
┌──────────────────┐
│ 👋 Olá, Mamãe!   │ ◄─── Blue Gradient Header
│ Jornada de Maria │
└──────────────────┘

┌──────────────────┐
│ Missão da Semana │
│ ┌──────────────┐ │
│ │   60%        │ │ ◄─── Animated Progress
│ │ ███████░░░░░░│ │
│ └──────────────┘ │
│ 2 tarefas falt.  │
│                  │
│ ✓ Exercício      │ ◄─── Green (Complete)
│ ▶️ Enviar vídeo  │ ◄─── Amber (In progress)
│ ⭐ Jogo          │ ◄─── Gray (Not started)
└──────────────────┘

┌──────────────────┐
│ 🎥 Enviar Vídeo  │
│                  │
│ [📱 Câmera]      │
│ [📁 Arquivo]     │
└──────────────────┘

┌──────────────────┐
│ ⭐⭐⭐☆☆         │ ◄─── Stars (3/5 with animation)
│ 3/5 Conquistadas │
│ Faltam 2 prêmios │
└──────────────────┘

┌──────────────────┐
│ 📢 Terapeuta     │
│ "Maria tá indo   │
│  muito bem!"     │
│ Hoje 14:30       │
└──────────────────┘

┌──────────────────┐
│ [Completar 🚀]   │ ◄─── Green CTA Button
└──────────────────┘
```

**Breakpoint**: 390px (iPhone SE)  
**Animações**: Progress (1s ease-out), Stars (bounce)

---

## 🎨 Component Visual Tokens

### Buttons
```
PRIMARY              SECONDARY            GHOST
┌──────────────┐    ┌──────────────┐    ┌──────────────┐
│ Começar Demo │    │ Agendar      │    │ Ver mais →   │
│ (Blue 600)   │    │ (White/Border)    │ (Blue text)  │
└──────────────┘    └──────────────┘    └──────────────┘
  Hover: 700         Hover: Gray-50       Hover: Blue-50
  Shadow: lg         Shadow: sm           Shadow: none
```

### Badges/Pills
```
┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐
│ ✓ Conf. │  │ ⏳ Pend.│  │ ✕ Cancel│  │ 🆕 Novo │
│ Green   │  │ Amber   │  │ Red     │  │ Purple  │
└─────────┘  └─────────┘  └─────────┘  └─────────┘
```

### Metric Cards
```
┌──────────────────────┐
│ 📊 Icon (colored)    │  ◄─── 40x40px, bg-color-100
│                      │
│ 47                   │  ◄─── 26px bold
│ Consultas este mês   │  ◄─── 13px muted
│ ↑ +12%               │  ◄─── green delta
└──────────────────────┘
```

---

## 🌈 Color Palette

### Primary Colors
```
Blue-600:    #2563EB  ━━━  Main CTA, Actives
Blue-500:    #3B82F6  ━━━  Hover
Blue-700:    #1D4ED8  ━━━  Pressed
```

### Status Colors
```
Green-500:   #22C55E  ━━━  Success, Confirmed
Amber-500:   #F59E0B  ━━━  Warning, Pending
Red-500:     #EF4444  ━━━  Error, Cancelled
Purple-500:  #A855F7  ━━━  New, Info
```

### Neutral Colors
```
Slate-900:   #0F172A  ━━━  Text, Dark
Slate-800:   #1E293B  ━━━  Text Secondary
Slate-500:   #64748B  ━━━  Muted
Slate-200:   #E2E8F0  ━━━  Border
Slate-50:    #F8FAFC  ━━━  Background
```

---

## 🎭 Spacing System

```
4px   ━ Minimal gaps
8px   ━ Small gaps (buttons)
12px  ━ Card padding
16px  ━ Component spacing
20px  ━ Section spacing
24px  ━ Large spacing
32px  ━ Hero spacing
48px  ━ Page padding
```

---

## 🔤 Typography Scale

```
Display    32px | 800  ━  H1 Landing
H1         24px | 700  ━  Page titles
H2         18px | 600  ━  Section headers
Body       14px | 400  ━  Regular text
Label      13px | 500  ━  Form labels
Caption    12px | 400  ━  Helper text
Mono       13px | 400  ━  Timestamps, codes
```

---

## 📐 Shadows

```
Shadow-sm:  0 1px 3px rgba(0,0,0,.06)  ━  Subtle
Shadow:     0 4px 12px rgba(0,0,0,.08) ━  Default
Shadow-lg:  0 10px 30px rgba(0,0,0,.12) ━ Heavy
```

---

## ✨ Animation Library

```
Transition:   150ms cubic-bezier(0.4, 0, 0.2, 1)
Progress:     1s ease-out (0% → 100%)
Bounce:       Elastic in/out
Hover:        Scale 1.05, shadow increase
```

---

## 🧩 Layout Grid

```
Desktop:   12 columns (1200px+)
Tablet:    8 columns (768px - 1199px)
Mobile:    4 columns (320px - 767px)
Gutter:    16px default
Max-width: 1280px (content)
Sidebar:   240px (fixed)
Header:    60px (sticky)
```

---

## 📊 Component Hierarchy

```
L0: Pages (Landing, Dashboard, Patient, Parent)
├─ L1: Layout (AppLayout, Sidebar, Header)
│  ├─ L2: Cards (Card, MetricCard, TaskCard)
│  │  ├─ L3: Badges (StatusBadge, Tag)
│  │  └─ L3: Buttons (Primary, Secondary, Ghost)
│  └─ L2: Chart
└─ L1: Forms (Input, Select, Textarea)
```

---

## 🎬 Interaction Patterns

### Hover State
```
Before: bg-white border-slate-200 shadow-sm
After:  bg-white border-blue-300 shadow-md
Time:   150ms ease-out
```

### Active State
```
Before: bg-slate-100
After:  bg-blue-600 text-white
Time:   Instant + 150ms animation
```

### Loading State
```
Before: Content
After:  Skeleton shimmer
Time:   0.5s fade-in
```

---

## 🚀 Performance Targets

```
Landing Page:    < 1.5s
Dashboard:       < 2.0s
Patient Detail:  < 2.0s
Parent Portal:   < 1.5s (mobile)

Lighthouse:      95+ (all metrics)
Core Web Vitals: All green
```

---

**Visual Design Completed! 🎨**

O design está 100% implementado com Tailwind CSS e pronto para uso em produção.

---

