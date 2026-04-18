use std::{net::SocketAddr, sync::Arc};

use argon2::{Argon2, PasswordHash, PasswordVerifier, password_hash};
use axum::{
    Json,
    extract::{ConnectInfo, Request, State},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{DecodingKey, Validation, decode};
use secrecy::ExposeSecret;
use serde::{Deserialize, Serialize};
use snafu::{Location, ResultExt, Snafu};
use tracing as log;

use crate::{
    AppContext, audit,
    server::{
        self, ClientStatusAndError,
        auth::{AuthenticUser, Claims, Role, User, create_access_token, create_refresh_token},
    },
};

#[derive(Snafu, Clone)]
#[my_error::stack_trace_debug]
pub enum Error {
    #[snafu(display("database error"))]
    Database {
        #[snafu(implicit)]
        location: Location,
        #[snafu(source)]
        error: Arc<sqlx::Error>,
    },
    #[snafu(display("password error"))]
    Password {
        #[snafu(implicit)]
        location: Location,
        error: password_hash::Error,
    },

    #[snafu(display("not a valid user"))]
    NotUser {
        #[snafu(implicit)]
        location: Location,
    },

    #[snafu(display("inactive user"))]
    InactiveUser {
        #[snafu(implicit)]
        location: Location,
    },

    #[snafu(display("creating access token"))]
    AccesToken {
        #[snafu(implicit)]
        location: Location,
        #[snafu(source)]
        source: super::Error,
    },

    #[snafu(display("invalid refresh token"))]
    InvalidRefreshToken {
        #[snafu(implicit)]
        location: Location,
    },

    #[snafu(display("user does not have required permission"))]
    UserPermission {
        #[snafu(implicit)]
        location: Location,
    },
}
impl ClientStatusAndError for Error {
    fn api(&self) -> &'static str {
        "auth"
    }
    fn client_status_and_error(&self) -> (StatusCode, server::ClientError) {
        match self {
            Error::AccesToken {
                location: _,
                source: _,
            }
            | Error::Database {
                error: _,
                location: _,
            } => (
                StatusCode::INTERNAL_SERVER_ERROR,
                server::ClientError::SERVICE_ERROR,
            ),

            Error::Password {
                location: _,
                error: password_hash::Error::Password,
            }
            | Error::NotUser { location: _ } => {
                (StatusCode::UNAUTHORIZED, server::ClientError::LOGIN_FAILED)
            }

            Error::UserPermission { location: _ }
            | Error::InvalidRefreshToken { location: _ }
            | Error::InactiveUser { location: _ }
            | Error::Password {
                location: _,
                error: _,
            } => (StatusCode::UNAUTHORIZED, server::ClientError::NO_AUTH),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
    pub role: Role,
}

pub async fn auth_middleware<S: AppContext>(
    State(state): State<Arc<S>>,
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let secret = state.base_secrets().auth.jwt_secret.expose_secret();

    let claims = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| StatusCode::UNAUTHORIZED)?
    .claims;

    let user = AuthenticUser {
        id: claims.sub.parse().map_err(|_| StatusCode::UNAUTHORIZED)?,
        username: claims.username,
        role: claims.role,
    };

    // Insert into request extensions for handlers to access
    req.extensions_mut().insert(user);

    Ok(next.run(req).await)
}

pub async fn login<S>(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<S>>,
    Json(req): Json<LoginRequest>,
) -> server::Result<Json<AuthResponse>>
where
    S: AppContext,
{
    log::info!(ip = addr.to_string(), "login request");

    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = $1")
        .bind(&req.username)
        .fetch_optional(state.db())
        .await
        .map_err(Arc::new)
        .context(DatabaseSnafu)?;

    let Some(user) = user else {
        audit::log_action_with_username(
            state.db(),
            &req.username,
            &audit::Action::LoginFailed,
            None,
            addr.ip(),
            false,
            None,
        )
        .await;
        return Err(NotUserSnafu.build().into());
    };

    if !user.is_active {
        log::warn!("login user inactive");
        return Err(InactiveUserSnafu.build().into());
    }

    let parsed_hash =
        PasswordHash::new(&user.password_hash).map_err(|error| PasswordSnafu { error }.build())?;

    Argon2::default()
        .verify_password(req.password.as_bytes(), &parsed_hash)
        .map_err(|error| PasswordSnafu { error }.build())?;

    let access_token = create_access_token(&user, &state.base_secrets().auth.jwt_secret)
        .context(AccesTokenSnafu)?;

    let refresh_token = create_refresh_token();

    let expires_at = chrono::Utc::now() + chrono::Duration::hours(8);

    sqlx::query("INSERT INTO sessions (user_id, refresh_token, expires_at) VALUES ($1, $2, $3)")
        .bind(user.id)
        .bind(&refresh_token)
        .bind(expires_at)
        .execute(state.db())
        .await
        .map_err(Arc::new)
        .context(DatabaseSnafu)?;

    sqlx::query("UPDATE users SET last_login = now() WHERE id = $1")
        .bind(user.id)
        .execute(state.db())
        .await
        .ok();

    log::info!("login success");

    Ok(Json(AuthResponse {
        access_token,
        refresh_token,
        expires_in: 900,
        role: user.role,
    }))
}

#[derive(Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[derive(Debug, sqlx::FromRow)]
#[allow(unused)]
pub struct SessionWithUser {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub username: String,
    pub role: Role,
    pub is_active: bool,
}

pub async fn refresh<S: AppContext>(
    State(state): State<Arc<S>>,
    Json(req): Json<RefreshRequest>,
) -> server::Result<Json<AuthResponse>> {
    // Find valid session
    let session = {
        sqlx::query_as::<_, SessionWithUser>(
            "SELECT s.id, s.user_id, u.username, u.role, u.is_active
                    FROM sessions s
                    JOIN users u ON u.id = s.user_id
                    WHERE s.refresh_token = $1 AND s.expires_at > now()",
        )
        .bind(req.refresh_token)
        .fetch_optional(state.db())
        .await
        .map_err(Arc::new)
        .context(DatabaseSnafu)?
        .ok_or(InvalidRefreshTokenSnafu.build())?
    };

    if !session.is_active {
        return Err(InactiveUserSnafu.build().into());
    }

    // Delete old session
    sqlx::query("DELETE FROM sessions WHERE id = $1")
        .bind(session.id)
        .execute(state.db())
        .await
        .map_err(Arc::new)
        .context(DatabaseSnafu)?;

    // Create new tokens
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = $1")
        .bind(session.username)
        .fetch_optional(state.db())
        .await
        .map_err(Arc::new)
        .context(DatabaseSnafu)?
        .ok_or(UserPermissionSnafu.build())?;

    let access_token = create_access_token(&user, &state.base_secrets().auth.jwt_secret)
        .context(AccesTokenSnafu)?;

    let new_refresh_token = create_refresh_token();
    let expires_at = chrono::Utc::now() + chrono::Duration::hours(8);

    sqlx::query("INSERT INTO sessions (user_id, refresh_token, expires_at) VALUES ($1, $2, $3)")
        .bind(user.id)
        .bind(&new_refresh_token)
        .bind(expires_at)
        .execute(state.db())
        .await
        .map_err(Arc::new)
        .context(DatabaseSnafu)?;

    Ok(Json(AuthResponse {
        access_token,
        refresh_token: new_refresh_token,
        expires_in: 900,
        role: user.role,
    }))
}

pub async fn logout<S: AppContext>(
    State(state): State<Arc<S>>,
    Json(req): Json<RefreshRequest>,
) -> StatusCode {
    let _ = sqlx::query("DELETE FROM sessions WHERE refresh_token = $1")
        .bind(&req.refresh_token)
        .execute(state.db())
        .await;

    StatusCode::OK
}
