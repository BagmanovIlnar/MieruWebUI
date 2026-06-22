use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};

use crate::mieru::build_simple_link;
use crate::models::{ProxyUser, ServerSettings};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/api/subscribe/{token}",
    params(("token" = String, Path, description = "Subscription token")),
    responses((status = 200, description = "Base64 subscription payload"))
)]
pub async fn subscribe(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> Result<impl IntoResponse, StatusCode> {
    if token != state.config.subscription_token {
        return Err(StatusCode::NOT_FOUND);
    }

    let users: Vec<ProxyUser> = sqlx::query_as("SELECT * FROM proxy_users ORDER BY name")
        .fetch_all(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let settings: ServerSettings = sqlx::query_as("SELECT * FROM server_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let parsed = settings
        .to_parsed()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut links = Vec::new();
    for user in &users {
        if let Ok(link) = build_simple_link(user, &parsed) {
            links.push(link);
        }
    }

    let payload = links.join("\n");
    let encoded = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, payload);

    Ok(([(axum::http::header::CONTENT_TYPE, "text/plain")], encoded))
}
