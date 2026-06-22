use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
};
use sqlx::SqlitePool;

use crate::mieru::{build_clash_config_for_user, build_simple_link, build_sn_link, clash_config_filename};
use crate::mita::sync_to_mita;
use crate::models::{
    CreateUserRequest, MitaSyncResult, ProxyUser, ServerSettings, UpdateUserRequest, UserDetailResponse,
    UserResponse, new_user_id, now_rfc3339,
};
use crate::state::AppState;

async fn fetch_settings_parsed(pool: &SqlitePool) -> Result<crate::models::ServerSettingsParsed, StatusCode> {
    let settings: ServerSettings = sqlx::query_as("SELECT * FROM server_settings WHERE id = 1")
        .fetch_one(pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    settings.to_parsed().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn validate_user_input(name: &str, password: &str) -> Result<(), StatusCode> {
    if name.trim().is_empty() || password.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    if name.len() > 64 || password.len() > 128 {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(())
}

#[utoipa::path(
    get,
    path = "/api/users",
    responses((status = 200, description = "List users", body = [ProxyUser])),
    security(("bearer_auth" = [])),
    tag = "users"
)]
pub async fn list_users(State(state): State<AppState>) -> Result<Json<Vec<ProxyUser>>, StatusCode> {
    let users: Vec<ProxyUser> = sqlx::query_as("SELECT * FROM proxy_users ORDER BY name")
        .fetch_all(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(users))
}

#[utoipa::path(
    post,
    path = "/api/users",
    request_body = CreateUserRequest,
    responses((status = 201, description = "User created", body = UserResponse)),
    security(("bearer_auth" = [])),
    tag = "users"
)]
pub async fn create_user(
    State(state): State<AppState>,
    Json(body): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<UserResponse>), StatusCode> {
    validate_user_input(&body.name, &body.password)?;

    let id = new_user_id();
    let now = now_rfc3339();

    sqlx::query(
        "INSERT INTO proxy_users (id, name, password, note, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&body.name)
    .bind(&body.password)
    .bind(&body.note)
    .bind(&now)
    .bind(&now)
    .execute(&state.pool)
    .await
    .map_err(|e| {
        if let sqlx::Error::Database(db) = &e {
            if db.is_unique_violation() {
                return StatusCode::CONFLICT;
            }
        }
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let user: ProxyUser = sqlx::query_as("SELECT * FROM proxy_users WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mita_sync = sync_to_mita(&state.pool, &state.config).await;
    let connection_link = build_connection_link(&state.pool, &user).await;

    Ok((
        StatusCode::CREATED,
        Json(UserResponse {
            user,
            connection_link,
            mita_sync,
        }),
    ))
}

#[utoipa::path(
    get,
    path = "/api/users/{id}",
    params(("id" = String, Path, description = "User ID")),
    responses((status = 200, description = "User details", body = UserDetailResponse)),
    security(("bearer_auth" = [])),
    tag = "users"
)]
pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<UserDetailResponse>, StatusCode> {
    let user: ProxyUser = sqlx::query_as("SELECT * FROM proxy_users WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let settings = fetch_settings_parsed(&state.pool).await?;
    let connection_link = build_simple_link(&user, &settings).ok();
    let sn_connection_link = build_sn_link(&user, &settings).ok();

    let subscription_url = format!(
        "{}/api/subscribe/{}",
        state.config.public_base_url.trim_end_matches('/'),
        state.config.subscription_token
    );
    let clash_config_url = format!(
        "{}/api/users/{}/clash.yaml",
        state.config.public_base_url.trim_end_matches('/'),
        user.id
    );
    let clash_config_yaml = build_clash_config_for_user(&user, &settings).ok();

    Ok(Json(UserDetailResponse {
        user,
        connection_link,
        sn_connection_link,
        subscription_url,
        clash_config_url,
        clash_config_yaml,
    }))
}

#[utoipa::path(
    get,
    path = "/api/users/{id}/clash.yaml",
    params(("id" = String, Path, description = "User ID")),
    responses((status = 200, description = "Clash/Mihomo YAML config for user")),
    security(("bearer_auth" = [])),
    tag = "users"
)]
pub async fn export_user_clash(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, StatusCode> {
    let user: ProxyUser = sqlx::query_as("SELECT * FROM proxy_users WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let settings = fetch_settings_parsed(&state.pool).await?;
    let yaml = build_clash_config_for_user(&user, &settings).map_err(|_| StatusCode::BAD_REQUEST)?;

    let filename = clash_config_filename(&user.name);
    let mut headers = HeaderMap::new();
    headers.insert(
        axum::http::header::CONTENT_TYPE,
        HeaderValue::from_static("text/yaml; charset=utf-8"),
    );
    headers.insert(
        axum::http::header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!("attachment; filename=\"{filename}\""))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );

    Ok((headers, yaml))
}

#[utoipa::path(
    put,
    path = "/api/users/{id}",
    params(("id" = String, Path, description = "User ID")),
    request_body = UpdateUserRequest,
    responses((status = 200, description = "User updated", body = UserResponse)),
    security(("bearer_auth" = [])),
    tag = "users"
)]
pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<UpdateUserRequest>,
) -> Result<Json<UserResponse>, StatusCode> {
    validate_user_input(&body.name, &body.password)?;

    let now = now_rfc3339();
    let result = sqlx::query(
        "UPDATE proxy_users SET name = ?, password = ?, note = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&body.name)
    .bind(&body.password)
    .bind(&body.note)
    .bind(&now)
    .bind(&id)
    .execute(&state.pool)
    .await
    .map_err(|e| {
        if let sqlx::Error::Database(db) = &e {
            if db.is_unique_violation() {
                return StatusCode::CONFLICT;
            }
        }
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    let user: ProxyUser = sqlx::query_as("SELECT * FROM proxy_users WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mita_sync = sync_to_mita(&state.pool, &state.config).await;
    let connection_link = build_connection_link(&state.pool, &user).await;

    Ok(Json(UserResponse {
        user,
        connection_link,
        mita_sync,
    }))
}

#[utoipa::path(
    delete,
    path = "/api/users/{id}",
    params(("id" = String, Path, description = "User ID")),
    responses((status = 200, description = "User deleted", body = MitaSyncResult)),
    security(("bearer_auth" = [])),
    tag = "users"
)]
pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<MitaSyncResult>, StatusCode> {
    let result = sqlx::query("DELETE FROM proxy_users WHERE id = ?")
        .bind(&id)
        .execute(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    let mita_sync = sync_to_mita(&state.pool, &state.config).await;
    Ok(Json(mita_sync))
}

async fn build_connection_link(pool: &SqlitePool, user: &ProxyUser) -> Option<String> {
    let settings: ServerSettings = sqlx::query_as("SELECT * FROM server_settings WHERE id = 1")
        .fetch_one(pool)
        .await
        .ok()?;
    let parsed = settings.to_parsed().ok()?;
    build_simple_link(user, &parsed).ok()
}
