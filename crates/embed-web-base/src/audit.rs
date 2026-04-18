use std::net::IpAddr;

use sqlx::{PgPool, Postgres};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, sqlx::Type)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum Action {
    Login,
    LoginFailed,
    Logout,
    RoleChanged,
}

pub async fn log_action<'a, A>(
    pool: &PgPool,
    user_id: Uuid,
    action: &'a A,
    resource: Option<&'a str>,
    ip: IpAddr,
    success: bool,
    details: Option<serde_json::Value>,
) where
    A: sqlx::Type<Postgres> + sqlx::Encode<'a, sqlx::Postgres>,
{
    let ip_value = match ip {
        IpAddr::V4(v4) => v4.to_string(),
        IpAddr::V6(v6) => v6.to_string(),
    };

    let _ = sqlx::query(
        r#"
            INSERT INTO
                audit_log (
                    user_id,
                    username,
                    action,
                    resource,
                    ip_address,
                    success,
                    details
                )
            SELECT
                u.id, u.username, $2, $3, $4, $5, $6
            FROM
                users u
            WHERE
                u.id = $1;
        "#
        .trim(),
    )
    .bind(user_id)
    .bind(action)
    .bind(resource)
    .bind(ip_value)
    .bind(success)
    .bind(details)
    .execute(pool)
    .await;
}

pub async fn log_action_with_username<'a, A>(
    pool: &PgPool,
    username: &'a str,
    action: &'a A,
    resource: Option<&'a str>,
    ip: IpAddr,
    success: bool,
    details: Option<serde_json::Value>,
) where
    A: sqlx::Type<Postgres> + sqlx::Encode<'a, sqlx::Postgres>,
{
    let ip_value = match ip {
        IpAddr::V4(v4) => v4.to_string(),
        IpAddr::V6(v6) => v6.to_string(),
    };

    let _ = sqlx::query(
        r#"
            INSERT INTO
                audit_log (
                    username,
                    action,
                    resource,
                    ip_address,
                    success,
                    details
                )
            VALUES
                $1, $2, $3, $4, $5, $6
        "#
        .trim(),
    )
    .bind(username)
    .bind(action)
    .bind(resource)
    .bind(ip_value)
    .bind(success)
    .bind(details)
    .execute(pool)
    .await;
}
