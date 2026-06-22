use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};

use crate::mieru::build_clash_subscription;
use crate::models::{ProxyUser, ServerSettings};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/api/subscribe/{token}",
    params(("token" = String, Path, description = "Subscription token")),
    responses((status = 200, description = "Clash/Mihomo YAML subscription"))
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

    let payload = build_clash_subscription(&users, &parsed).map_err(|_| StatusCode::BAD_REQUEST)?;

    Ok((
        [(
            axum::http::header::CONTENT_TYPE,
            "text/yaml; charset=utf-8",
        )],
        payload,
    ))
}
