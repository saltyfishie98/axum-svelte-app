mod admin;
mod auth;
mod profile;
mod public;

use std::{sync::Arc, time::Instant};

use axum::{
    Json, Router,
    body::Body,
    extract::Request,
    http::{StatusCode, header},
    middleware,
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use rust_embed::Embed;
use serde_json::json;
use uuid::Uuid;

use crate::server;

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) trait ClientStatusAndError: std::fmt::Debug + Send + Sync {
    fn api(&self) -> &'static str;
    fn client_status_and_error(&self) -> (StatusCode, ClientError);
}

#[derive(Debug, Clone)]
pub(crate) struct Error(Arc<dyn ClientStatusAndError>);
impl Error {
    fn client_status_and_error(&self, uuid: Uuid) -> (StatusCode, ClientError) {
        let out = self.0.client_status_and_error();

        if out.0.as_u16() >= 500 || out.1 == ClientError::SERVICE_ERROR {
            tracing::warn!(uuid = %uuid.to_string(), "server error while using '{}' api {:#?}", self.0.api(), self.0);
        }

        out
    }
}
impl<T> From<T> for Error
where
    T: ClientStatusAndError + 'static,
{
    fn from(value: T) -> Self {
        Error(Arc::new(value))
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let mut response = StatusCode::INTERNAL_SERVER_ERROR.into_response();
        response.extensions_mut().insert(self);
        response
    }
}

#[derive(Debug, Clone, Copy, strum_macros::AsRefStr, PartialEq)]
#[allow(non_camel_case_types)]
pub enum ClientError {
    LOGIN_FAILED,
    NO_AUTH,
    INVALID_CREDENTIALS,
    SERVICE_ERROR,
}

pub trait AppContext {
    fn base_config(&self) -> &crate::BaseConfig;
    fn base_secrets(&self) -> &crate::BaseSecret;
    fn db(&self) -> &sqlx::postgres::PgPool;
    fn app_start_instant(&self) -> Instant;
}

pub fn router<A, S>(state: S) -> Router
where
    A: Embed + 'static,
    S: AppContext + Send + Sync + 'static,
{
    let state = Arc::new(state);

    let public = Router::new()
        .route("/api/health", get(public::health))
        .route("/api/auth/login", post(auth::api::login))
        .route("/api/auth/refresh", post(auth::api::refresh));

    let protected = Router::new()
        .route("/api/me", get(profile::api::me))
        .route("/api/me/password", post(profile::api::password))
        .route("/api/auth/logout", post(auth::api::logout))
        .route("/api/diagnostics", get(admin::api::diagnostics::<S>))
        .route("/api/admin/users/{id}", put(admin::api::update_user))
        .route(
            "/api/admin/users",
            get(admin::api::list_users).post(admin::api::create_user),
        )
        .route(
            "/api/admin/users/{id}/password",
            post(admin::api::reset_password),
        )
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::api::auth_middleware,
        ));

    Router::new()
        .merge(public)
        .merge(protected)
        .fallback(static_handler::<A>)
        .layer(middleware::map_response(main_response_mapper))
        .with_state(state)
}

#[derive(derive_more::Debug)]
#[debug(", reason:\n{_reason}\n-> {_location}")]
struct SomeError {
    error: (StatusCode, server::ClientError),
    _location: std::panic::Location<'static>,
    _reason: String,
}
impl SomeError {
    #[track_caller]
    fn new(reason: impl AsRef<str>, error: (StatusCode, server::ClientError)) -> Self {
        Self {
            error,
            _location: *std::panic::Location::caller(),
            _reason: reason.as_ref().into(),
        }
    }
}
impl ClientStatusAndError for SomeError {
    fn api(&self) -> &'static str {
        "[root]"
    }

    fn client_status_and_error(&self) -> (StatusCode, ClientError) {
        let Self {
            error: (status, client_error),
            _location,
            _reason,
        } = self;
        (*status, *client_error)
    }
}

async fn static_handler<A>(req: Request<Body>) -> Result<Response>
where
    A: rust_embed::Embed,
{
    let path = req.uri().path().trim_start_matches('/');

    if path.starts_with("api") {
        return Err(SomeError::new(
            format!("invalid api endpoint '{path}'"),
            (StatusCode::NOT_FOUND, ClientError::SERVICE_ERROR),
        )
        .into());
    }

    let path = if path.is_empty() { "index.html" } else { path };

    match A::get(path) {
        Some(file) => {
            let mime = mime_guess::from_path(path)
                .first_or_octet_stream()
                .to_string();

            Ok(([(header::CONTENT_TYPE, mime)], file.data.to_vec()).into_response())
        }
        None => match A::get("index.html") {
            Some(file) => {
                let html = (
                    [(header::CONTENT_TYPE, "text/html".to_string())],
                    file.data.to_vec(),
                );
                Ok(html.into_response())
            }
            None => Err(SomeError::new(
                "asset not found",
                (StatusCode::NOT_FOUND, ClientError::SERVICE_ERROR),
            )
            .into()),
        },
    }
}

async fn main_response_mapper(res: Response) -> Response {
    let uuid = Uuid::new_v4();

    let service_error = res.extensions().get::<server::Error>();
    let client_status_error = service_error.map(|se| se.client_status_and_error(uuid));

    let error_response = client_status_error
        .as_ref()
        .map(|(status_code, client_error)| {
            let client_error_body = json!({
                "error": {
                    "type": client_error.as_ref(),
                    "req_uuid": uuid,
                }
            });

            // TODO: log response

            (*status_code, Json(client_error_body)).into_response()
        });

    error_response.unwrap_or(res)
}
