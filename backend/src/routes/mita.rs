use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::IntoResponse,
};

use crate::mita::{build_mita_config, detect_mita};
use crate::models::{MitaInfoResponse, MitaStatusResponse, ProxyUser, ServerSettings};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/api/mita/status",
    responses((status = 200, description = "Mita sync status", body = MitaStatusResponse)),
    security(("bearer_auth" = [])),
    tag = "mita"
)]
pub async fn mita_status(
    State(state): State<AppState>,
) -> Result<Json<MitaStatusResponse>, StatusCode> {
    let settings: ServerSettings = sqlx::query_as("SELECT * FROM server_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(MitaStatusResponse {
        last_mita_applied_at: settings.last_mita_applied_at,
        last_mita_apply_status: settings.last_mita_apply_status,
    }))
}

#[utoipa::path(
    get,
    path = "/api/mita/info",
    responses((status = 200, description = "Mita installation info", body = MitaInfoResponse)),
    security(("bearer_auth" = [])),
    tag = "mita"
)]
pub async fn mita_info(State(state): State<AppState>) -> Json<MitaInfoResponse> {
    Json(detect_mita(&state.config.mita_bin_path))
}

#[utoipa::path(
    get,
    path = "/api/mita/export",
    responses((status = 200, description = "Mita JSON config")),
    security(("bearer_auth" = [])),
    tag = "mita"
)]
pub async fn mita_export(State(state): State<AppState>) -> Result<impl IntoResponse, StatusCode> {
    let users: Vec<ProxyUser> = sqlx::query_as("SELECT * FROM proxy_users ORDER BY name")
        .fetch_all(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let settings: ServerSettings = sqlx::query_as("SELECT * FROM server_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let port_bindings = settings
        .parse_bindings()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let config = build_mita_config(&users, &settings, &port_bindings);

    let json =
        serde_json::to_string_pretty(&config).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((
        [
            (axum::http::header::CONTENT_TYPE, "application/json"),
            (
                axum::http::header::CONTENT_DISPOSITION,
                "attachment; filename=\"mita_config.json\"",
            ),
        ],
        json,
    ))
}
