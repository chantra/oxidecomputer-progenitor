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
}

#[derive(Clone, Debug)]
///Client for Parameter override test
///
///Minimal API for testing parameter overrides
///
///Version: v1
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
pub const API_VERSION: &str = "v1";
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

impl<C: progenitor_client::HttpSend> Client<C> {
    ///Gets a key
    ///
    ///Sends a `GET` request to `/key`
    ///
    ///Arguments:
    /// - `key`: The same key parameter that overlaps with the path level
    ///   parameter
    /// - `unique_key`: A key parameter that will not be overridden by the path
    ///   spec
    ///```ignore
    /// let response = client.key_get()
    ///    .key(key)
    ///    .unique_key(unique_key)
    ///    .send()
    ///    .await;
    /// ```
    pub fn key_get(&self) -> builder::KeyGet<'_, C> {
        builder::KeyGet::new(self)
    }
}

/// Types for composing operation parameters.
#[allow(clippy::all)]
pub mod builder {
    use super::types;
    #[allow(unused_imports)]
    use super::{
        encode_path, ByteStream, Error, HttpRequestBuilder, HttpResponse, HttpSend, OperationInfo,
        ResponseValue, API_VERSION,
    };
    ///Builder for [`Client::key_get`]
    ///
    ///[`Client::key_get`]: super::Client::key_get
    #[derive(Debug, Clone)]
    pub struct KeyGet<'a, C: progenitor_client::HttpSend = progenitor_client::ReqwestClient> {
        client: &'a super::Client<C>,
        key: Result<Option<bool>, String>,
        unique_key: Result<Option<::std::string::String>, String>,
    }

    impl<'a, C: progenitor_client::HttpSend> KeyGet<'a, C> {
        pub fn new(client: &'a super::Client<C>) -> Self {
            Self {
                client: client,
                key: Ok(None),
                unique_key: Ok(None),
            }
        }

        pub fn key<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.key = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `bool` for key failed".to_string());
            self
        }

        pub fn unique_key<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.unique_key = value.try_into().map(Some).map_err(|_| {
                "conversion to `:: std :: string :: String` for unique_key failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/key`
        pub async fn send(self) -> Result<ResponseValue<()>, Error<()>> {
            let Self {
                client,
                key,
                unique_key,
            } = self;
            let key = key.map_err(Error::InvalidRequest)?;
            let unique_key = unique_key.map_err(Error::InvalidRequest)?;
            let url = format!("{}/key", client.baseurl,);
            let mut header_map = ::http::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::http::header::HeaderName::from_static("api-version"),
                ::http::header::HeaderValue::from_static(API_VERSION),
            );
            let response = client
                .http_client
                .request(::http::Method::GET, url)
                .query(&progenitor_client::QueryParam::new("key", &key))
                .query(&progenitor_client::QueryParam::new(
                    "uniqueKey",
                    &unique_key,
                ))
                .headers(header_map)
                .send()
                .await
                .map_err(|e| Error::CommunicationError(Box::new(e)))?;
            match progenitor_client::HttpResponse::status(&response).as_u16() {
                200u16 => Ok(ResponseValue::empty(response)),
                _ => Err(Error::UnexpectedResponse(
                    progenitor_client::UnexpectedResponse {
                        status: progenitor_client::HttpResponse::status(&response),
                        headers: progenitor_client::HttpResponse::headers(&response).clone(),
                    },
                )),
            }
        }
    }
}

/// Items consumers will typically use such as the Client and
/// extension traits.
pub mod prelude {
    #[allow(unused_imports)]
    pub use super::Client;
}
