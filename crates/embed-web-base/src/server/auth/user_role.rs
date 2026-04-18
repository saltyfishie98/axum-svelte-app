use axum::{
    extract::FromRequestParts,
    http::{StatusCode, request::Parts},
};

use crate::server::auth::{AuthenticUser, Role};

#[allow(unused)]
pub struct Viewer(pub AuthenticUser);

#[allow(unused)]
pub struct Operator(pub AuthenticUser);

#[allow(unused)]
pub struct Engineer(pub AuthenticUser);

#[allow(unused)]
pub struct Admin(pub AuthenticUser);

#[allow(unused)]
pub struct SuperAdmin(pub AuthenticUser);

impl<S: Send + Sync> FromRequestParts<S> for AuthenticUser {
    type Rejection = StatusCode;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        std::future::ready(
            parts
                .extensions
                .get::<AuthenticUser>()
                .cloned()
                .ok_or(StatusCode::UNAUTHORIZED),
        )
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Viewer {
    type Rejection = StatusCode;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        std::future::ready(
            parts
                .extensions
                .get::<AuthenticUser>()
                .cloned()
                .ok_or(StatusCode::UNAUTHORIZED)
                .and_then(|user| {
                    if user.role >= Role::Viewer {
                        Ok(Viewer(user))
                    } else {
                        Err(StatusCode::FORBIDDEN)
                    }
                }),
        )
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Operator {
    type Rejection = StatusCode;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        std::future::ready(
            parts
                .extensions
                .get::<AuthenticUser>()
                .cloned()
                .ok_or(StatusCode::UNAUTHORIZED)
                .and_then(|user| {
                    if user.role >= Role::Operator {
                        Ok(Operator(user))
                    } else {
                        Err(StatusCode::FORBIDDEN)
                    }
                }),
        )
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Engineer {
    type Rejection = StatusCode;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        std::future::ready(
            parts
                .extensions
                .get::<AuthenticUser>()
                .cloned()
                .ok_or(StatusCode::UNAUTHORIZED)
                .and_then(|user| {
                    if user.role >= Role::Engineer {
                        Ok(Engineer(user))
                    } else {
                        Err(StatusCode::FORBIDDEN)
                    }
                }),
        )
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Admin {
    type Rejection = StatusCode;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        std::future::ready(
            parts
                .extensions
                .get::<AuthenticUser>()
                .cloned()
                .ok_or(StatusCode::UNAUTHORIZED)
                .and_then(|user| {
                    if user.role >= Role::Admin {
                        Ok(Admin(user))
                    } else {
                        Err(StatusCode::FORBIDDEN)
                    }
                }),
        )
    }
}

impl<S: Send + Sync> FromRequestParts<S> for SuperAdmin {
    type Rejection = StatusCode;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        std::future::ready(
            parts
                .extensions
                .get::<AuthenticUser>()
                .cloned()
                .ok_or(StatusCode::UNAUTHORIZED)
                .and_then(|user| {
                    if user.role >= Role::SuperAdmin {
                        Ok(SuperAdmin(user))
                    } else {
                        Err(StatusCode::FORBIDDEN)
                    }
                }),
        )
    }
}
