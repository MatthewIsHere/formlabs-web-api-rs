// Derived from cloudflare-rs (BSD-3-Clause)
// Source: https://github.com/cloudflare/cloudflare-rs
// Modified for formlabs-web-api
use crate::framework::endpoint::{EndpointSpec, RequestBody};
use crate::framework::response::ApiFailureKind;
use crate::framework::{self, ClientConfig};
use crate::framework::{
    Environment, auth::Credentials, response::ApiFailure, response::ApiResponse,
};
use http::StatusCode;
use reqwest::Request;
use std::borrow::Cow;
use std::net::SocketAddr;
use tracing::trace;

pub struct Client {
    environment: Environment,
    credentials: Credentials,
    http_client: reqwest::Client,
}

impl Client {
    pub fn new(
        credentials: Credentials,
        config: ClientConfig,
        environment: Environment,
    ) -> Result<Client, crate::framework::Error> {
        let mut builder = reqwest::Client::builder()
            .default_headers(config.default_headers)
            .timeout(config.http_timeout);

        if let Some(address) = config.resolve_ip {
            let url = url::Url::from(&environment);
            builder = builder.resolve(
                url.host_str()
                    .expect("Environment url should have a hostname"),
                SocketAddr::new(address, 443),
            );
        }

        let http_client = builder.build().map_err(framework::Error::ClientBuild)?;

        Ok(Client {
            environment,
            credentials,
            http_client,
        })
    }

    fn build_request<Endpoint>(
        &self,
        token: Option<&str>,
        endpoint: &Endpoint,
    ) -> Result<Request, ApiFailure>
    where
        Endpoint: EndpointSpec + Send + Sync,
    {
        let url = endpoint.url(&self.environment);
        let method = endpoint.method();
        trace!(%url, %method, "making API request");
        let mut req = self.http_client.request(method.clone(), url.clone());

        if let Some(body) = endpoint.body() {
            match body {
                RequestBody::Json(data) => {
                    req = req.json(&data);
                }
                RequestBody::UrlEncoded(data) => {
                    let encoded = serde_urlencoded::to_string(data)
                        .map_err(|e| ApiFailure::new(ApiFailureKind::Serialize("url-encoded body", Box::new(e)), url.clone(), method.clone()))?;
                    req = req.body(encoded);
                }
            }
        }

        if let Some(content_type) = endpoint.content_type() {
            if content_type != Cow::Borrowed("multipart/form-data") {
                req = req.header(reqwest::header::CONTENT_TYPE, content_type.as_ref());
            }
        }

        if let Some(token) = token {
            req = req.header("Authorization", "bearer ".to_string() + &token);
        }

        Ok(req.build().map_err(|e| ApiFailure::new(ApiFailureKind::Serialize("request url", Box::new(e)), url, method))?)
    }

    /// Issue an API request of the given type.
    pub async fn request<Endpoint>(&self, endpoint: &Endpoint) -> ApiResponse<Endpoint::Response>
    where
        Endpoint: EndpointSpec + Send + Sync,
    {
        // Calling credentials.token() requires the client in order to refresh credentials.
        // The endpoint::auth() guard avoids recursion loops by avoiding token queries on endpoints that
        // do not require authorization (e.g. obtaining a token)
        let token = if endpoint.auth() {
            self.credentials.token(self).await?.into()
        } else {
            None
        };
        let token_ref = token.as_deref().map(|s| s.as_str());

        let req = self.build_request(token_ref, endpoint)?;
        let url = req.url().clone();
        let method = req.method().clone();
        let res = self.http_client.execute(req).await
            .map_err(|e| ApiFailure::new(ApiFailureKind::Connection(Box::new(e)), url.clone(), method.clone()))?;
        let status = res.status();

        match status {
            // Currently the API only responds with JSON
            StatusCode::OK => Ok(res.json()
                .await
                .map_err(|e| ApiFailure::new_with_status(ApiFailureKind::Deserialize(Box::new(e)), url.clone(), method.clone(), status.clone()))?),
            StatusCode::UNAUTHORIZED => Err(ApiFailureKind::Unauthorized(res.json()
                .await
                .map_err(|e| ApiFailure::new_with_status(ApiFailureKind::Deserialize(Box::new(e)), url.clone(), method.clone(), status.clone()))?)),
            StatusCode::BAD_REQUEST => Err(ApiFailureKind::BadRequest(res.json()
                .await
                .map_err(|e| ApiFailure::new_with_status(ApiFailureKind::Deserialize(Box::new(e)), url.clone(), method.clone(), status.clone()))?)),
            StatusCode::NOT_FOUND => Err(ApiFailureKind::NotFound),
            // Handle rate-limiting responses
            StatusCode::TOO_MANY_REQUESTS => {
                // let retry: String = res
                //     .headers()
                //     .get("Retry-after")
                //     .map(|v| v.to_str().unwrap_or_default())
                //     .unwrap_or("N/A")
                //     .to_string();
                let retry = String::from("hello");
                Err(ApiFailureKind::RateLimit(retry.into()))
            }
            // Handle all other cases and 5xx errors with Unknown code,
            // since it's unknown if those errors return ApiErrorResponse
            code => Err(ApiFailureKind::UnexpectedStatus(code)),
        }
        .map_err(|e| ApiFailure::new_with_status(e, url, method, status))
    }
}
