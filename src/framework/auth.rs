use std::{ops::Deref, sync::{Arc, Mutex}, time::Duration};
use crate::{
    endpoints::auth::RequestAccessToken,
    framework::{Client, response::ApiResponse},
};
use arc_swap::ArcSwapOption;
use time::UtcDateTime;

/// Public credentials type.
///
/// Can either be:
/// - a static bearer token
/// - client credentials that fetch + cache a token with server-provided TTL
#[derive(Debug)]
#[allow(private_interfaces)]
pub enum Credentials {
    Client(ClientCredentials),
    Token(Arc<String>),
}

#[derive(Debug)]
struct ClientCredentials {
    id: String,
    secret: String,

    cache: ArcSwapOption<CachedToken>,
    refresh_lock: Mutex<()>,
}

#[derive(Debug, Clone)]
struct CachedToken {
    token: Arc<String>,
    expires: UtcDateTime,
}

impl Credentials {
    /// Create client credentials (token is fetched lazily and cached)
    pub fn new_client(id: impl Into<String>, secret: impl Into<String>) -> Self {
        Credentials::Client(ClientCredentials {
            id: id.into(),
            secret: secret.into(),
            cache: ArcSwapOption::new(None),
            refresh_lock: Mutex::new(())
        })
    }

    /// Create static token credentials
    pub fn new_token(token: impl Into<String>) -> Self {
        Credentials::Token(Arc::new(token.into()))
    }

    /// Get a valid access token
    ///
    /// - Static token: returned directly
    /// - Client credentials: fetched and cached until expiry
    pub async fn token(&self, client: &Client) -> ApiResponse<Arc<String>> {
        match self {
            Credentials::Token(t) => Ok(t.clone()),

            Credentials::Client(c) => {
                let now = UtcDateTime::now();

                // Token existed and was not expired
                if let Some(c) = c.cache.load().deref()
                    && now < c.expires
                {
                    // debug!(token=%c.token, "got token");
                    return Ok(c.token.clone());
                }

                

                // Token does not exist, fetch it and store
                let _lock = c.refresh_lock.lock()
                    .expect("credentials token refresh lock mutex was poisoned");

                // Double check that in our wait time the token was not refreshed
                if let Some(c) = c.cache.load().deref()
                    && now < c.expires
                {
                    // debug!(token=%c.token, "got token in refresh via cache");
                    return Ok(c.token.clone());
                }
                

                let req = RequestAccessToken {
                    client_id: c.id.clone(),
                    client_secret: c.secret.clone(),
                };

                let res = Box::pin(client.request(&req)).await?;
                let token = Arc::new(res.token);
                let new_cached = CachedToken {
                    token: token.clone(),
                    expires: now + Duration::from_secs(res.expires_in.into()),
                };

                c.cache.store(Arc::new(new_cached).into());
                // debug!(token=%token, "got token with a refresh");
                Ok(token)
            }
        }
    }

    /// Explicitly invalidate cached token (client credentials only)
    pub async fn invalidate(&self) {
        if let Credentials::Client(c) = self {
            c.cache.store(None);
        }
    }
}
