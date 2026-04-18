use std::sync::Arc;

use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{self, rand_core::OsRng},
};
use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use snafu::{Location, ResultExt, Snafu};

use crate::{
    AppContext,
    server::{self, auth::AuthenticUser},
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
    #[snafu(display("wrong existing password"))]
    WrongPassword {
        #[snafu(implicit)]
        location: Location,
    },
    #[snafu(display("password hashing error"))]
    PasswordHash {
        #[snafu(implicit)]
        location: Location,
        error: password_hash::Error,
    },
}
impl server::ClientStatusAndError for Error {
    fn api(&self) -> &'static str {
        "profile"
    }

    fn client_status_and_error(&self) -> (axum::http::StatusCode, server::ClientError) {
        match self {
            Error::PasswordHash {
                location: _,
                error: _,
            }
            | Error::Database {
                location: _,
                error: _,
            } => (
                StatusCode::INTERNAL_SERVER_ERROR,
                server::ClientError::SERVICE_ERROR,
            ),
            Error::WrongPassword { location: _ } => (
                StatusCode::UNAUTHORIZED,
                server::ClientError::INVALID_CREDENTIALS,
            ),
        }
    }
}

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct MeResponse {
    pub username: String,
    pub role: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_login: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

pub async fn me<S>(
    user: AuthenticUser,
    State(state): State<Arc<S>>,
) -> server::Result<Json<MeResponse>>
where
    S: AppContext,
{
    let row = sqlx::query_as::<_, MeResponse>(
        "SELECT username, role, created_at, last_login FROM users WHERE id = $1",
    )
    .bind(user.id)
    .fetch_one(state.db())
    .await
    .map_err(Arc::new)
    .context(DatabaseSnafu)?;

    Ok(Json(MeResponse {
        username: row.username,
        role: row.role,
        created_at: row.created_at,
        last_login: row.last_login,
    }))
}

pub async fn password<S>(
    user: AuthenticUser,
    State(state): State<Arc<S>>,
    Json(req): Json<ChangePasswordRequest>,
) -> server::Result<StatusCode>
where
    S: AppContext,
{
    let stored = sqlx::query_scalar::<_, String>("SELECT password_hash FROM users WHERE id = $1")
        .bind(user.id)
        .fetch_one(state.db())
        .await
        .map_err(Arc::new)
        .context(DatabaseSnafu)?;

    let parsed_hash =
        PasswordHash::new(&stored).map_err(|error| PasswordHashSnafu { error }.build())?;

    Argon2::default()
        .verify_password(req.current_password.as_bytes(), &parsed_hash)
        .map_err(|error| match error {
            password_hash::Error::Password => WrongPasswordSnafu.build(),
            _ => PasswordHashSnafu { error }.build(),
        })?;

    let salt = password_hash::SaltString::generate(&mut OsRng);
    let new_hash = Argon2::default()
        .hash_password(req.new_password.as_bytes(), &salt)
        .map_err(|error| PasswordHashSnafu { error }.build())?
        .to_string();

    sqlx::query("UPDATE users SET password_hash = $1 WHERE id = $2")
        .bind(new_hash)
        .bind(user.id)
        .execute(state.db())
        .await
        .map_err(Arc::new)
        .context(DatabaseSnafu)?;

    Ok(StatusCode::OK)
}
