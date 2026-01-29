use http::Method;
use serde::{Deserialize, Serialize};

use crate::framework::endpoint::{EndpointSpec, RequestBody};

#[derive(Debug, Clone, Serialize)]
pub struct RequestAccessToken {
    pub client_id: String,
    pub client_secret: String
}

#[derive(Serialize)]
pub struct RequestAccessTokenBody {
    grant_type: &'static str,
    #[serde(flatten)]
    creds: RequestAccessToken
}

impl EndpointSpec for RequestAccessToken {
    type Response = GrantResponse;
    type Request = RequestAccessTokenBody;

    fn method(&self) -> Method { Method::POST }
    fn path(&self) -> String { "developer/v1/o/token/".to_string() }
    fn body(&'_ self) -> Option<RequestBody<'_, Self::Request>> {
        let body = RequestAccessTokenBody {
            creds: self.clone(),
            grant_type: "client_credentials"
        };
        RequestBody::UrlEncoded(body.into()).into()
    }
    fn auth(&self) -> bool { false }
}

#[derive(Deserialize)]
pub struct GrantResponse {
    #[serde(rename = "access_token")]
    pub token: String,
    pub token_type: String,
    pub expires_in: u32,
    pub scope: String
}


#[derive(Serialize, Debug, Clone)]
pub struct RevokeAccessToken {
    pub client_id: String,
    pub client_secret: String,
    pub token: String
}

impl EndpointSpec for RevokeAccessToken {
    type Request = Self;
    type Response = ();

    fn method(&self) -> Method { Method::POST }
    fn path(&self) -> String { "o/revoke_token".to_string() }
    fn body(&'_ self) -> Option<RequestBody<'_, Self::Request>> { RequestBody::UrlEncoded(self.into()).into() }
    fn auth(&self) -> bool { false }
}