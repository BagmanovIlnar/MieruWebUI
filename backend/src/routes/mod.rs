pub mod mita;
pub mod settings;
pub mod subscription;
pub mod users;

use axum::{
    Router,
    routing::{get, post},
};
use tower_http::cors::{Any, CorsLayer};

use crate::auth::middleware::require_auth;
use crate::auth::{login, me};
use crate::state::AppState;

pub fn api_router(state: AppState) -> Router {
    let public = Router::new()
        .route("/auth/login", post(login))
        .route("/subscribe/{token}", get(subscription::subscribe))
        .with_state(state.clone());

    let protected = Router::new()
        .route("/auth/me", get(me))
        .route("/users", get(users::list_users).post(users::create_user))
        .route(
            "/users/{id}",
            get(users::get_user)
                .put(users::update_user)
                .delete(users::delete_user),
        )
        .route("/users/{id}/clash.yaml", get(users::export_user_clash))
        .route("/settings", get(settings::get_settings).put(settings::update_settings))
        .route("/mita/status", get(mita::mita_status))
        .route("/mita/info", get(mita::mita_info))
        .route("/mita/export", get(mita::mita_export))
        .layer(axum::middleware::from_fn_with_state(state.clone(), require_auth))
        .with_state(state.clone());

    Router::new()
        .nest("/api", public.merge(protected))
        .layer(
            CorsLayer::new()
                .allow_origin(
                    state
                        .config
                        .cors_origin
                        .parse::<axum::http::HeaderValue>()
                        .unwrap_or_else(|_| "http://localhost:5173".parse().unwrap()),
                )
                .allow_methods(Any)
                .allow_headers(Any),
        )
}
