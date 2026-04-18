pub mod api;
pub mod user_role;

use jsonwebtoken::{EncodingKey, Header, encode};
use rand::RngExt;
use secrecy::ExposeSecret;
use serde::{Deserialize, Serialize};
use snafu::{Location, ResultExt, Snafu};

#[derive(Snafu, Clone)]
#[my_error::stack_trace_debug]
pub enum Error {
    TokenGeneration {
        #[snafu(implicit)]
        location: Location,
        #[snafu(source)]
        error: jsonwebtoken::errors::Error,
    },
}

#[derive(Debug, sqlx::FromRow)]
#[allow(unused)]
pub struct User {
    id: uuid::Uuid,
    username: String,
    password_hash: String,
    role: Role,
    is_active: bool,
    created_at: chrono::DateTime<chrono::Utc>,
    last_login: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, PartialOrd, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "TEXT", rename_all = "lowercase")]
pub enum Role {
    Viewer,
    Operator,
    Engineer,
    Admin,
    #[serde(rename = "superadmin")]
    #[sqlx(rename = "superadmin")]
    SuperAdmin,
}

#[derive(Clone)]
#[allow(unused)]
pub struct AuthenticUser {
    pub id: uuid::Uuid,
    pub username: String,
    pub role: Role,
}

#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub username: String,
    pub role: Role,
    pub exp: usize,
    pub iat: usize,
}

fn create_access_token(user: &User, secret: &secrecy::SecretString) -> Result<String, Error> {
    let now = chrono::Utc::now();
    let claims = Claims {
        sub: user.id.to_string(),
        username: user.username.clone(),
        role: user.role,
        iat: now.timestamp() as usize,
        exp: (now + chrono::Duration::minutes(15)).timestamp() as usize,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.expose_secret().as_bytes()),
    )
    .context(TokenGenerationSnafu)
}

fn create_refresh_token() -> String {
    const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut rng = rand::rng();
    (0..64)
        .map(|_| CHARSET[rng.random_range(0..CHARSET.len())] as char)
        .collect()
}
