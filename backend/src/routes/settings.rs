use axum::{Json, extract::State, http::StatusCode};

use crate::mita::sync_to_mita;
use crate::models::{ServerSettings, SettingsResponse, UpdateSettingsRequest};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "/api/settings",
    responses((status = 200, description = "Server settings", body = SettingsResponse)),
    security(("bearer_auth" = [])),
    tag = "settings"
)]
pub async fn get_settings(State(state): State<AppState>) -> Result<Json<SettingsResponse>, StatusCode> {
    let settings: ServerSettings = sqlx::query_as("SELECT * FROM server_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(SettingsResponse {
        settings: settings.to_parsed().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        mita_sync: None,
    }))
}

#[utoipa::path(
    put,
    path = "/api/settings",
    request_body = UpdateSettingsRequest,
    responses((status = 200, description = "Settings updated", body = SettingsResponse)),
    security(("bearer_auth" = [])),
    tag = "settings"
)]
pub async fn update_settings(
    State(state): State<AppState>,
    Json(body): Json<UpdateSettingsRequest>,
) -> Result<Json<SettingsResponse>, StatusCode> {
    if body.server_address.len() > 255 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let port_bindings = crate::models::normalize_port_bindings(body.port_bindings);
    let port_bindings_json =
        serde_json::to_string(&port_bindings).map_err(|_| StatusCode::BAD_REQUEST)?;

    sqlx::query(
        "UPDATE server_settings SET server_address = ?, profile_name = ?, port_bindings = ?, mtu = ?, multiplexing = ?, handshake_mode = ?, logging_level = ? WHERE id = 1",
    )
    .bind(&body.server_address)
    .bind(&body.profile_name)
    .bind(&port_bindings_json)
    .bind(body.mtu)
    .bind(&body.multiplexing)
    .bind(&body.handshake_mode)
    .bind(&body.logging_level)
    .execute(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let settings: ServerSettings = sqlx::query_as("SELECT * FROM server_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mita_sync = sync_to_mita(&state.pool, &state.config).await;

    Ok(Json(SettingsResponse {
        settings: settings.to_parsed().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        mita_sync: Some(mita_sync),
    }))
}
