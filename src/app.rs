use leptos::prelude::*;
use leptos::*;
use leptos_router::*;

use crate::components::layout::AppLayout;
use crate::pages::dashboard::DashboardPage;
use crate::pages::landing::LandingPage;
use crate::pages::parent::ParentPage;
use crate::pages::patient::PatientPage;

#[component]
pub fn App() -> impl IntoView {
    (view! {
        <Router>
            <Routes>
                <Route path="" view=LandingPage />
                <Route path="/dashboard" view=|| {
                    let view = view! { <AppLayout><DashboardPage /></AppLayout> };
                    view.into_view()
                } />
                <Route path="/patient/:id" view=|| {
                    let view = view! { <AppLayout><PatientPage /></AppLayout> };
                    view.into_view()
                } />
                <Route path="/parent/:patient_id" view=|| {
                    let view = view! { <ParentPage /> };
                    view.into_view()
                } />
                <Route path="/*" view=|| {
                    let view = view! { <LandingPage /> };
                    view.into_view()
                } />
            </Routes>
        </Router>
    })
    .into_view()
}
