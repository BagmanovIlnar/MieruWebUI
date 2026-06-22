use axum::{
    extract::FromRequestParts,
    http::{StatusCode, request::Parts},
};

use super::jwt::Claims;

impl<S> FromRequestParts<S> for Claims
where
    S: Send + Sync,
{
    type Rejection = StatusCode;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl std::future::Future<Output = Result<Self, Self::Rejection>> + Send {
        async move {
            parts
                .extensions
                .get::<Claims>()
                .cloned()
                .ok_or(StatusCode::UNAUTHORIZED)
        }
    }
}
