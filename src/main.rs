use leptos::prelude::*;
use leptos::*;
use leptos_axum::LeptosRoutes;
use leptos_meta::*;
use leptos_router::*;
use std::net::SocketAddr;
use tower_http::services::fs::ServeDir;

mod app;
mod components;
mod mock;
mod pages;

use app::App;

#[cfg(not(feature = "hydrate"))]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let leptos_options = leptos::get_configuration(None)
        .await
        .unwrap()
        .leptos_options;
    let routes = leptos_axum::generate_route_list(|| view! { <App /> });

    let app = axum::Router::new()
        .leptos_routes(&leptos_options, routes, || view! { <App /> })
        .fallback_service(ServeDir::new("target/site/public"))
        .with_state(leptos_options);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    println!("🚀 Server running at http://{}", addr);

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use wasm_bindgen::prelude::*;
    _ = console_error_panic_hook::set_once();
    leptos::mount_to_body(|| {
        view! { <App /> }
    });
}
