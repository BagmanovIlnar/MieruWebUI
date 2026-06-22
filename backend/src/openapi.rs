use utoipa::OpenApi;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};

use crate::auth::{LoginRequest, LoginResponse};
use crate::models::{
    AdminInfo, CreateUserRequest, MitaConfigJson, MitaInfoResponse, MitaStatusResponse,
    MitaSyncResult, PortBinding, ProxyUser, ServerSettingsParsed, SettingsResponse,
    UpdateSettingsRequest, UpdateUserRequest, UserDetailResponse, UserResponse,
};

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::auth::login,
        crate::auth::me,
        crate::routes::users::list_users,
        crate::routes::users::create_user,
        crate::routes::users::get_user,
        crate::routes::users::export_user_clash,
        crate::routes::users::update_user,
        crate::routes::users::delete_user,
        crate::routes::settings::get_settings,
        crate::routes::settings::update_settings,
        crate::routes::mita::mita_status,
        crate::routes::mita::mita_info,
        crate::routes::mita::mita_export,
        crate::routes::subscription::subscribe,
    ),
    components(schemas(
        LoginRequest,
        LoginResponse,
        AdminInfo,
        ProxyUser,
        CreateUserRequest,
        UpdateUserRequest,
        UserResponse,
        UserDetailResponse,
        ServerSettingsParsed,
        SettingsResponse,
        UpdateSettingsRequest,
        PortBinding,
        MitaSyncResult,
        MitaStatusResponse,
        MitaInfoResponse,
        MitaConfigJson,
    )),
    modifiers(&SecurityAddon),
    tags(
        (name = "auth", description = "Authentication"),
        (name = "users", description = "Proxy user management"),
        (name = "settings", description = "Server settings"),
        (name = "mita", description = "Mita integration"),
    )
)]
pub struct ApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}
