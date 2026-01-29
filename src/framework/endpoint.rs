// Derived from cloudflare-rs (BSD-3-Clause)
// Source: https://github.com/cloudflare/cloudflare-rs
// Modified for formlabs-web-api
use crate::framework::Environment;
use maybe_owned::MaybeOwned;
use serde::{Deserialize, Serialize};
use url::Url;

pub use reqwest::Method;

pub(crate) use spec::EndpointSpec;

pub enum RequestBody<'a, T: Serialize> {
    Json(MaybeOwned<'a, T>),
    UrlEncoded(MaybeOwned<'a, T>)
}

pub mod spec {
    use serde::de::DeserializeOwned;
    use std::borrow::Cow;


    use super::*;

    /// Represents a specification for an API call that can be built into an HTTP request and sent.
    /// New endpoints should implement this trait.
    ///
    /// If the request succeeds, the call will resolve to a `ResultType`.
    pub trait EndpointSpec {
        /// The JSON response type for this endpoint, if any.
        type Response: DeserializeOwned;
        /// The type to serialize into the request body. Use `()` and no not override body if not using a body.
        type Request: Serialize;
        /// The HTTP Method used for this endpoint (e.g. GET, PATCH, DELETE)
        fn method(&self) -> Method;
        /// The relative URL path for this endpoint
        fn path(&self) -> String;

        /// The url-encoded query string associated with this endpoint. Defaults to `None`.
        ///
        /// Implementors should inline this.
        #[inline]
        fn query(&self) -> Option<String> {
            None
        }

        /// The HTTP body associated with this endpoint. If not implemented, defaults to `None`.
        ///
        /// Implementors should inline this.
        #[inline]
        fn body(&self) -> Option<RequestBody<'_, Self::Request>> {
            None
        }

        /// Builds and returns a formatted full URL, including query, for the endpoint.
        ///
        /// Implementors should generally not override this.
        fn url(&self, environment: &Environment) -> Url {
            let mut url = Url::from(environment).join(&self.path()).unwrap();
            url.set_query(self.query().as_deref());
            url
        }

        /// If `body` is populated, set return the Content-Type header value
        ///
        /// Implementors generally do not need to override this.
        fn content_type(&self) -> Option<Cow<'static, str>> {
            match Self::body(self) {
                Some(RequestBody::Json(_)) => Some(Cow::Borrowed("application/json")),
                Some(RequestBody::UrlEncoded(_)) => Some(Cow::Borrowed("application/x-www-form-urlencoded")),
                None => None,
            }
        }

        /// Whether or not API tokens must be used to query this endpoint.
        ///
        /// Implementors should only override this if their endpoint (e.g. /o/token) does not require auth
        fn auth(&self) -> bool { true }
    }
}
// // Auto-implement the public Endpoint trait for EndpointInternal implementors.
// impl<T, U: EndpointSpec> Endpoint<T> for U {}
// /// An API call that can be built into an HTTP request and sent.
// ///
// /// If the request succeeds, the call will resolve to a `ResultType`.
// // pub trait Endpoint<ResultType>: EndpointSpec {}

// // /// A utility function for serializing parameters into a URL query string.
// // #[inline]
// // pub fn serialize_query<Q: Serialize>(q: &Q) -> Option<String> {
// //     serde_urlencoded::to_string(q).ok()
// // }

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Paged<T> {
    pub count: u32,
    pub next: Option<Url>,
    pub previous: Option<Url>,
    pub results: Vec<T>
}