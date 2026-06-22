mod auth;
mod config;
mod db;
mod mieru;
mod mita;
mod models;
mod openapi;
mod routes;
mod state;

use axum::Router;
use std::net::SocketAddr;
use tower_http::services::{ServeDir, ServeFile};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use auth::sync_admin;
use config::AppConfig;
use openapi::ApiDoc;
use routes::api_router;
use state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env()?;
    std::fs::create_dir_all(&config.data_dir)?;
    let pool = db::create_pool(&config.database_url).await?;
    sync_admin(&pool, &config.admin_username, &config.admin_password).await?;

    let state = AppState {
        pool,
        config: config.clone(),
    };

    let api = api_router(state);

    let static_dir = std::path::Path::new("../frontend/dist");
    let app = if static_dir.exists() {
        api.merge(
            Router::new()
                .nest_service("/assets", ServeDir::new(static_dir.join("assets")))
                .fallback_service(ServeFile::new(static_dir.join("index.html"))),
        )
    } else {
        api
    };

    let app = app.merge(SwaggerUi::new("/swagger").url("/api-docs/openapi.json", ApiDoc::openapi()));

    let addr: SocketAddr = config.bind_addr.parse()?;
    tracing::info!("MieruWebUI listening on http://{addr}");
    tracing::info!("Swagger UI: http://{addr}/swagger");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
