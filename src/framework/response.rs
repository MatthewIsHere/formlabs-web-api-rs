use http::{Method, StatusCode};
use serde::Deserialize;
use url::Url;
use std::error::Error as StdError;
use std::fmt::Debug;
use std::fmt::{self, Display};
use thiserror::Error;

pub type ApiResponse<Success> = Result<Success, ApiFailure>;

/// Formlabs returns a different 401 JSON response for the auth endpoints. 
/// Thus, we merge error and detail.
#[derive(Deserialize, Debug, Clone)]
pub struct UnauthorizedResponse {
    pub error: Option<String>,
    pub detail: Option<String>
}
impl Display for UnauthorizedResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(msg) = &self.error {
            write!(f, "{}", msg)
        } else if let Some(msg) = &self.detail {
            write!(f, "{}", msg)
        } else {
            write!(f, "{}", "{No Message Provided}")
        }
    }
}
impl StdError for UnauthorizedResponse {}

#[derive(Deserialize, Debug, Clone)]
pub struct BadRequestResponse {
    pub error: String,
    pub error_description: Option<String>,
}
impl Display for BadRequestResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.error)?;
        if let Some(description) = &self.error_description {
            write!(f, "\n{}", description)?;
        }
        Ok(())
    }
}
impl StdError for BadRequestResponse {}

#[derive(Debug, Clone, Default)]
pub struct RetryAfter(Option<String>);
impl Display for RetryAfter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.as_deref().unwrap_or("N/A"))
    }
}
impl From<String> for RetryAfter {
    fn from(value: String) -> Self {
        Self(value.into())
    }
}

#[derive(Debug, Error)]
pub enum ApiFailureKind {
    #[error("not found")]
    NotFound,

    #[error("unauthorized: {0}")]
    Unauthorized(UnauthorizedResponse),

    #[error("bad request: {0}")]
    BadRequest(BadRequestResponse),

    #[error("request was rate limited (Retry-After: {0})")]
    RateLimit(RetryAfter),

    #[error("unexpected HTTP status {0}")]
    UnexpectedStatus(StatusCode),

    #[error("failed to serialize the {0}")]
    Serialize(&'static str, #[source] Box<dyn StdError + Send + Sync>),

    #[error("failed to deserialize response body")]
    Deserialize(#[source] Box<dyn StdError + Send + Sync>),

    #[error("failed to send the request")]
    Connection(#[source] Box<dyn StdError + Send + Sync>)
}


#[derive(Debug)]
pub struct ApiFailure {
    pub kind: ApiFailureKind,

    pub ctx: FailureContext
}

impl Display for ApiFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(status) = self.ctx.status {
            write!(f, "[({}) {} {}]: {}", status.as_u16(), self.ctx.method.as_str(), self.ctx.url, self.kind.to_string())
        } else {
            write!(f, "[{} {}]: {}", self.ctx.method.as_str(), self.ctx.url, self.kind.to_string())
        }
    }
}
impl StdError for ApiFailure {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.kind.source()
    }
}

impl ApiFailure {
    pub fn new(kind: ApiFailureKind, url: Url, method: Method) -> Self {
        ApiFailure {
            kind,
            ctx: FailureContext { method, url, status: None }
        }
    }
    pub fn new_with_status(kind: ApiFailureKind, url: Url, method: Method, status: StatusCode) -> Self {
        ApiFailure {
            kind,
            ctx: FailureContext { method, url, status: Some(status) }
        }
    }
}

#[derive(Debug, Clone)]
pub struct FailureContext {
    pub method: Method,
    pub url: Url,
    pub status: Option<StatusCode>
}