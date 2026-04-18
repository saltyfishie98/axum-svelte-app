use std::time::Duration;

use argon2::{
    Argon2, PasswordHasher,
    password_hash::{SaltString, rand_core::OsRng},
};
use secrecy::ExposeSecret;
use snafu::{Location, ResultExt, Snafu};
use sqlx::{Pool, Postgres, migrate::MigrateError};

use crate::{BaseConfig, BaseSecret};

#[derive(Snafu)]
#[my_error::stack_trace_debug]
pub enum Error {
    #[snafu(display("error applying migration"))]
    Migration {
        #[snafu(implicit)]
        location: Location,
        #[snafu(source)]
        error: MigrateError,
    },
    #[snafu(display("error while running initial app setup"))]
    InitialSetup {
        #[snafu(implicit)]
        location: Location,
        message: String,
    },
}

pub async fn setup(config: &BaseConfig, secrets: &BaseSecret) -> Result<Pool<Postgres>, Error> {
    let opt = sqlx::postgres::PgConnectOptions::new()
        .host(&config.database.host)
        .port(config.database.port)
        .database(&config.database.db_name)
        .username(&config.database.user)
        .password(secrets.database.password.expose_secret())
        .statement_cache_capacity(100);

    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(10))
        .connect_lazy_with(opt);

    sqlx::migrate!("../../migrations")
        .run(&pool)
        .await
        .context(MigrationSnafu)?;

    tracing::info!("migrations applied");

    ensure_admin_user(&pool, &secrets.auth.admin_password).await?;

    Ok(pool)
}

async fn ensure_admin_user(
    pool: &sqlx::PgPool,
    admin_password: &secrecy::SecretString,
) -> Result<(), Error> {
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await
        .map_err(|e| {
            InitialSetupSnafu {
                message: format!("check any users failed, reason: {e}"),
            }
            .build()
        })?;

    if count.0 > 0 {
        return Ok(());
    }

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(admin_password.expose_secret().as_bytes(), &salt)
        .map_err(|e| {
            InitialSetupSnafu {
                message: format!("check any users failed, reason: {e}"),
            }
            .build()
        })?
        .to_string();

    sqlx::query("INSERT INTO users (username, password_hash, role) VALUES ($1, $2, $3)")
        .bind("app-admin")
        .bind(hash)
        .bind("superadmin")
        .execute(pool)
        .await
        .map_err(|e| {
            InitialSetupSnafu {
                message: format!("failed to create admin, reason: {e}"),
            }
            .build()
        })?;

    Ok(())
}
