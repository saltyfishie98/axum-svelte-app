pub mod api {
    use std::{sync::Arc, time::Instant};

    use argon2::{
        Argon2, PasswordHasher,
        password_hash::{self, SaltString, rand_core::OsRng},
    };
    use axum::{
        Json,
        extract::{Path, State},
        http::StatusCode,
    };
    use serde::{Deserialize, Serialize};
    use serde_json::{Value, json};
    use snafu::{Location, Snafu};

    use crate::{
        AppContext,
        server::{self, ClientStatusAndError, auth::user_role},
    };

    #[derive(Snafu, Clone)]
    #[my_error::stack_trace_debug]
    pub enum Error {
        #[snafu(display("database error"))]
        Database {
            #[snafu(implicit)]
            location: Location,
            error: String,
        },

        #[snafu(display("missing user"))]
        MissingUser {
            #[snafu(implicit)]
            location: Location,
        },

        #[snafu(display("password hashing"))]
        PasswordHashing {
            #[snafu(implicit)]
            location: Location,
            error: password_hash::Error,
        },
    }
    impl ClientStatusAndError for Error {
        fn api(&self) -> &'static str {
            "admin"
        }
        fn client_status_and_error(&self) -> (StatusCode, server::ClientError) {
            match self {
                Error::PasswordHashing {
                    location: _,
                    error: _,
                }
                | Error::Database {
                    location: _,
                    error: _,
                }
                | Error::MissingUser { location: _ } => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    server::ClientError::SERVICE_ERROR,
                ),
            }
        }
    }

    #[derive(sqlx::FromRow, Serialize)]
    pub struct UserRow {
        pub id: uuid::Uuid,
        pub username: String,
        pub role: String,
        pub is_active: bool,
        pub created_at: chrono::DateTime<chrono::Utc>,
        pub last_login: Option<chrono::DateTime<chrono::Utc>>,
    }

    #[derive(Deserialize)]
    pub struct CreateUserRequest {
        pub username: String,
        pub password: String,
        pub role: String,
    }

    #[derive(Deserialize)]
    pub struct UpdateUserRequest {
        pub role: String,
        pub is_active: bool,
    }

    #[derive(Deserialize)]
    pub struct ResetPasswordRequest {
        pub password: String,
    }

    pub async fn diagnostics<S>(
        user_role::Admin(user): user_role::Admin,
        State(state): State<Arc<S>>,
    ) -> Json<Value>
    where
        S: AppContext,
    {
        tracing::info!(role = ?user.role, "accessing diagnostics");

        let log_level = state.base_config().server.log_level.as_str();

        let start = Instant::now();
        let db_ok = sqlx::query("SELECT 1").fetch_one(state.db()).await.is_ok();
        let size = state.db().size();
        let idle = state.db().num_idle();
        let db_user = &state.base_config().database.user;
        let db_name = &state.base_config().database.db_name;

        Json(json!({
            "uptime_secs": state.app_start_instant().elapsed().as_secs(),
            "log_level": log_level,
            "database": {
                "user": db_user,
                "database": db_name,
                "connection": if db_ok {"connected"} else {"degraded"},
                "pool_size": size,
                "pool_idle": idle,
                "latency_ms": start.elapsed().as_millis(),
            }
        }))
    }

    // List users
    pub async fn list_users<S: AppContext>(
        _user: user_role::Admin,
        State(state): State<Arc<S>>,
    ) -> server::Result<Json<Vec<UserRow>>> {
        let users = sqlx::query_as::<_, UserRow>(
            "SELECT id, username, role, is_active, created_at, last_login 
         FROM users WHERE role != 'superadmin' ORDER BY created_at",
        )
        .fetch_all(state.db())
        .await
        .map_err(|e| {
            DatabaseSnafu {
                error: e.to_string(),
            }
            .build()
        })?;

        Ok(Json(users))
    }

    // Create user
    pub async fn create_user<S: AppContext>(
        _user: user_role::Admin,
        State(state): State<Arc<S>>,
        Json(req): Json<CreateUserRequest>,
    ) -> server::Result<Json<UserRow>> {
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(req.password.as_bytes(), &salt)
            .map_err(|error| PasswordHashingSnafu { error }.build())?
            .to_string();

        let user = sqlx::query_as::<_, UserRow>(
            "INSERT INTO users (username, password_hash, role) 
         VALUES ($1, $2, $3)
         RETURNING id, username, role, is_active, created_at, last_login",
        )
        .bind(&req.username)
        .bind(&hash)
        .bind(&req.role)
        .fetch_one(state.db())
        .await
        .map_err(|e| {
            DatabaseSnafu {
                error: e.to_string(),
            }
            .build()
        })?;

        Ok(Json(user))
    }

    // Update user role / active status
    pub async fn update_user<S: AppContext>(
        _user: user_role::Admin,
        State(state): State<Arc<S>>,
        Path(user_id): Path<uuid::Uuid>,
        Json(req): Json<UpdateUserRequest>,
    ) -> server::Result<Json<UserRow>> {
        let user = sqlx::query_as::<_, UserRow>(
            "UPDATE users SET role = $1, is_active = $2
         WHERE id = $3
         RETURNING id, username, role, is_active, created_at, last_login",
        )
        .bind(&req.role)
        .bind(req.is_active)
        .bind(user_id)
        .fetch_optional(state.db())
        .await
        .map_err(|e| {
            DatabaseSnafu {
                error: e.to_string(),
            }
            .build()
        })?
        .ok_or(MissingUserSnafu.build())?;

        Ok(Json(user))
    }

    // Reset password
    pub async fn reset_password<S: AppContext>(
        _user: user_role::Admin,
        State(state): State<Arc<S>>,
        Path(user_id): Path<uuid::Uuid>,
        Json(req): Json<ResetPasswordRequest>,
    ) -> server::Result<StatusCode> {
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(req.password.as_bytes(), &salt)
            .map_err(|error| PasswordHashingSnafu { error }.build())?
            .to_string();

        sqlx::query("UPDATE users SET password_hash = $1 WHERE id = $2")
            .bind(&hash)
            .bind(user_id)
            .execute(state.db())
            .await
            .map_err(|e| {
                DatabaseSnafu {
                    error: e.to_string(),
                }
                .build()
            })?;

        // Kill all their sessions
        sqlx::query("DELETE FROM sessions WHERE user_id = $1")
            .bind(user_id)
            .execute(state.db())
            .await
            .ok();

        Ok(StatusCode::OK)
    }
}
