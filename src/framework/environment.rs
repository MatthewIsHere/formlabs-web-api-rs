// Derived from cloudflare-rs (BSD-3-Clause)
// Source: https://github.com/cloudflare/cloudflare-rs
// Modified for formlabs-web-api

/// Which environment (host path) to use for API calls
/// The user of this enum must ensure that the Custom variant contains a valid URL, otherwise a panic occurs.
/// The Environment URL is usually static, so the unwrap is acceptable.
#[derive(Debug, Clone)]
pub enum Environment {
    /// The production endpoint: `https://api.formlabs.com/developer/v1/`
    Production,
    /// A custom endpoint (for example, a `mockito` server)
    Custom(String),
}

impl From<&Environment> for url::Url {
    fn from(environment: &Environment) -> Self {
        match environment {
            Environment::Production => {
                url::Url::parse("https://api.formlabs.com/developer/v1/").unwrap()
            }
            Environment::Custom(url) => url::Url::parse(url.as_str()).unwrap(),
        }
    }
}