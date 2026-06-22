pub mod guard;
pub mod jwt;
pub mod middleware;
pub mod password;

pub use jwt::Claims;

use axum::{Json, extract::State, http::StatusCode};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use utoipa::ToSchema;

use crate::auth::jwt::create_token;
use crate::auth::password::{hash_password, verify_password};
use crate::models::AdminInfo;
use crate::state::AppState;

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LoginResponse {
    pub token: String,
    pub expires_at: String,
}

pub async fn sync_admin(pool: &SqlitePool, username: &str, password: &str) -> anyhow::Result<()> {
    let existing: Option<(i64, String, String)> = sqlx::query_as(
        "SELECT id, username, password_hash FROM admin_credentials ORDER BY id LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;

    match existing {
        None => {
            let hash = hash_password(password)?;
            sqlx::query("INSERT INTO admin_credentials (username, password_hash) VALUES (?, ?)")
                .bind(username)
                .bind(hash)
                .execute(pool)
                .await?;
            tracing::info!("Admin user '{}' created from environment", username);
        }
        Some((id, stored_username, stored_hash)) => {
            let password_matches = verify_password(password, &stored_hash).unwrap_or(false);
            if stored_username == username && password_matches {
                return Ok(());
            }

            let hash = hash_password(password)?;
            sqlx::query("UPDATE admin_credentials SET username = ?, password_hash = ? WHERE id = ?")
                .bind(username)
                .bind(hash)
                .bind(id)
                .execute(pool)
                .await?;
            tracing::info!("Admin credentials synced from environment");
        }
    }

    Ok(())
}

#[utoipa::path(
    post,
    path = "/api/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = LoginResponse),
        (status = 401, description = "Invalid credentials")
    ),
    tag = "auth"
)]
pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, StatusCode> {
    let row: Option<(String,)> = sqlx::query_as(
        "SELECT password_hash FROM admin_credentials WHERE username = ?",
    )
    .bind(&body.username)
    .fetch_optional(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let Some((hash,)) = row else {
        return Err(StatusCode::UNAUTHORIZED);
    };

    if !verify_password(&body.password, &hash).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let expires_at = Utc::now() + Duration::hours(state.config.jwt_expiry_hours);
    let token = create_token(
        &body.username,
        expires_at.timestamp(),
        &state.config.jwt_secret,
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(LoginResponse {
        token,
        expires_at: expires_at.to_rfc3339(),
    }))
}

#[utoipa::path(
    get,
    path = "/api/auth/me",
    responses(
        (status = 200, description = "Current admin", body = AdminInfo),
        (status = 401, description = "Unauthorized")
    ),
    security(("bearer_auth" = [])),
    tag = "auth"
)]
pub async fn me(claims: Claims) -> Json<AdminInfo> {
    Json(AdminInfo {
        username: claims.sub,
    })
}
