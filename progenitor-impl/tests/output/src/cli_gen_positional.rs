#[allow(unused_imports)]
use progenitor_client::{encode_path, HttpRequestBuilder, HttpResponse, HttpSend, OperationInfo};
#[allow(unused_imports)]
pub use progenitor_client::{ByteStream, Error, ResponseValue};
/// Types used as operation parameters and responses.
#[allow(clippy::all)]
pub mod types {
    /// Error types.
    pub mod error {
        /// Error from a `TryFrom` or `FromStr` implementation.
        pub struct ConversionError(::std::borrow::Cow<'static, str>);
        impl ::std::error::Error for ConversionError {}
        impl ::std::fmt::Display for ConversionError {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
                ::std::fmt::Display::fmt(&self.0, f)
            }
        }

        impl ::std::fmt::Debug for ConversionError {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
                ::std::fmt::Debug::fmt(&self.0, f)
            }
        }

        impl From<&'static str> for ConversionError {
            fn from(value: &'static str) -> Self {
                Self(value.into())
            }
        }

        impl From<String> for ConversionError {
            fn from(value: String) -> Self {
                Self(value.into())
            }
        }
    }

    ///`UnoBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "required"
    ///  ],
    ///  "properties": {
    ///    "gateway": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct UnoBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub gateway: ::std::option::Option<::std::string::String>,
        pub required: ::serde_json::Value,
    }
}

#[derive(Clone, Debug)]
///Client for CLI gen test
///
///Test case to exercise CLI generation
///
///Version: 9000
pub struct Client<C: progenitor_client::HttpSend = progenitor_client::ReqwestClient> {
    pub(crate) baseurl: String,
    pub(crate) http_client: C,
}

impl Client {
    /// Create a new client.
    ///
    /// `baseurl` is the base URL provided to the internal
    /// `reqwest::Client`, and should include a scheme and hostname,
    /// as well as port and a path stem if applicable.
    pub fn new(baseurl: &str) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let client = {
            let dur = ::std::time::Duration::from_secs(15u64);
            reqwest::ClientBuilder::new()
                .connect_timeout(dur)
                .timeout(dur)
        };
        #[cfg(target_arch = "wasm32")]
        let client = reqwest::ClientBuilder::new();
        Self::new_with_client(baseurl, client.build().unwrap())
    }

    /// Construct a new client with an existing `reqwest::Client`,
    /// allowing more control over its configuration.
    ///
    /// `baseurl` is the base URL provided to the internal
    /// `reqwest::Client`, and should include a scheme and hostname,
    /// as well as port and a path stem if applicable.
    pub fn new_with_client(baseurl: &str, client: reqwest::Client) -> Self {
        Self {
            baseurl: baseurl.to_string(),
            http_client: progenitor_client::ReqwestClient::new(client),
        }
    }
}

/// The API version from the OpenAPI spec.
pub const API_VERSION: &str = "9000";
impl<C: progenitor_client::HttpSend> Client<C> {
    /// Construct a new client with a custom HTTP client
    /// implementing the [`HttpSend`] trait.
    ///
    /// This enables using alternative HTTP backends such as
    /// tower services.
    ///
    /// `baseurl` is the base URL to which requests are made,
    /// and should include a scheme and hostname, as well as port
    /// and a path stem if applicable.
    pub fn new_with_http(baseurl: &str, http_client: C) -> Self {
        Self {
            baseurl: baseurl.to_string(),
            http_client,
        }
    }

    /// Get the base URL to which requests are made.
    pub fn baseurl(&self) -> &str {
        self.baseurl.as_str()
    }

    /// Get a reference to the underlying HTTP client.
    pub fn http_client(&self) -> &C {
        &self.http_client
    }
}

#[allow(clippy::all)]
impl<C: progenitor_client::HttpSend> Client<C> {
    ///Sends a `GET` request to `/uno`
    pub async fn uno<'a>(
        &'a self,
        gateway: &'a str,
        body: &'a types::UnoBody,
    ) -> Result<ResponseValue<ByteStream>, Error<()>> {
        let url = format!("{}/uno", self.baseurl,);
        let mut header_map = ::http::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::http::header::HeaderName::from_static("api-version"),
            ::http::header::HeaderValue::from_static(API_VERSION),
        );
        let response = self
            .http_client
            .request(::http::Method::GET, url)
            .json(&body)
            .query(&progenitor_client::QueryParam::new("gateway", &gateway))
            .headers(header_map)
            .send()
            .await
            .map_err(|e| Error::CommunicationError(Box::new(e)))?;
        match progenitor_client::HttpResponse::status(&response).as_u16() {
            200..=299 => Ok(ResponseValue::stream(response)),
            _ => Err(Error::UnexpectedResponse(
                progenitor_client::UnexpectedResponse {
                    status: progenitor_client::HttpResponse::status(&response),
                    headers: progenitor_client::HttpResponse::headers(&response).clone(),
                },
            )),
        }
    }
}

/// Items consumers will typically use such as the Client.
pub mod prelude {
    #[allow(unused_imports)]
    pub use super::Client;
}
