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

    ///`EnrolBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "EnrolBody",
    ///  "type": "object",
    ///  "required": [
    ///    "host",
    ///    "key"
    ///  ],
    ///  "properties": {
    ///    "host": {
    ///      "type": "string"
    ///    },
    ///    "key": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EnrolBody {
        pub host: ::std::string::String,
        pub key: ::std::string::String,
    }

    ///`GlobalJobsResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "GlobalJobsResult",
    ///  "type": "object",
    ///  "required": [
    ///    "summary"
    ///  ],
    ///  "properties": {
    ///    "summary": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/ReportSummary"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct GlobalJobsResult {
        pub summary: ::std::vec::Vec<ReportSummary>,
    }

    ///`OutputRecord`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "msg",
    ///    "stream",
    ///    "time"
    ///  ],
    ///  "properties": {
    ///    "msg": {
    ///      "type": "string"
    ///    },
    ///    "stream": {
    ///      "type": "string"
    ///    },
    ///    "time": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct OutputRecord {
        pub msg: ::std::string::String,
        pub stream: ::std::string::String,
        pub time: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    ///`PingResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "PingResult",
    ///  "type": "object",
    ///  "required": [
    ///    "host",
    ///    "ok"
    ///  ],
    ///  "properties": {
    ///    "host": {
    ///      "type": "string"
    ///    },
    ///    "ok": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct PingResult {
        pub host: ::std::string::String,
        pub ok: bool,
    }

    ///`ReportFinishBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "ReportFinishBody",
    ///  "type": "object",
    ///  "required": [
    ///    "duration_millis",
    ///    "end_time",
    ///    "exit_status",
    ///    "id"
    ///  ],
    ///  "properties": {
    ///    "duration_millis": {
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "end_time": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "exit_status": {
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/ReportId"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ReportFinishBody {
        pub duration_millis: i32,
        pub end_time: ::chrono::DateTime<::chrono::offset::Utc>,
        pub exit_status: i32,
        pub id: ReportId,
    }

    ///`ReportId`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "host",
    ///    "job",
    ///    "pid",
    ///    "time",
    ///    "uuid"
    ///  ],
    ///  "properties": {
    ///    "host": {
    ///      "type": "string"
    ///    },
    ///    "job": {
    ///      "type": "string"
    ///    },
    ///    "pid": {
    ///      "type": "integer",
    ///      "format": "uint64",
    ///      "minimum": 0.0
    ///    },
    ///    "time": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "uuid": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ReportId {
        pub host: ::std::string::String,
        pub job: ::std::string::String,
        pub pid: u64,
        pub time: ::chrono::DateTime<::chrono::offset::Utc>,
        pub uuid: ::std::string::String,
    }

    ///`ReportOutputBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "ReportOutputBody",
    ///  "type": "object",
    ///  "required": [
    ///    "id",
    ///    "record"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "$ref": "#/components/schemas/ReportId"
    ///    },
    ///    "record": {
    ///      "$ref": "#/components/schemas/OutputRecord"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ReportOutputBody {
        pub id: ReportId,
        pub record: OutputRecord,
    }

    ///`ReportResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "ReportResult",
    ///  "type": "object",
    ///  "required": [
    ///    "existed_already"
    ///  ],
    ///  "properties": {
    ///    "existed_already": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ReportResult {
        pub existed_already: bool,
    }

    ///`ReportStartBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "ReportStartBody",
    ///  "type": "object",
    ///  "required": [
    ///    "id",
    ///    "script",
    ///    "start_time"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "$ref": "#/components/schemas/ReportId"
    ///    },
    ///    "script": {
    ///      "type": "string"
    ///    },
    ///    "start_time": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ReportStartBody {
        pub id: ReportId,
        pub script: ::std::string::String,
        pub start_time: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    ///`ReportSummary`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "age_seconds",
    ///    "duration_seconds",
    ///    "host",
    ///    "job",
    ///    "status",
    ///    "when"
    ///  ],
    ///  "properties": {
    ///    "age_seconds": {
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "duration_seconds": {
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "host": {
    ///      "type": "string"
    ///    },
    ///    "job": {
    ///      "type": "string"
    ///    },
    ///    "status": {
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "when": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ReportSummary {
        pub age_seconds: i32,
        pub duration_seconds: i32,
        pub host: ::std::string::String,
        pub job: ::std::string::String,
        pub status: i32,
        pub when: ::chrono::DateTime<::chrono::offset::Utc>,
    }
}

#[derive(Clone, Debug)]
///Client for Keeper API
///
///report execution of cron jobs through a mechanism other than mail
///
///Version: 1.0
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
pub const API_VERSION: &str = "1.0";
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
    ///Sends a `POST` request to `/enrol`
    ///
    ///Arguments:
    /// - `authorization`: Authorization header (bearer token)
    /// - `body`
    pub async fn enrol<'a>(
        &'a self,
        authorization: &'a str,
        body: &'a types::EnrolBody,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!("{}/enrol", self.baseurl,);
        let mut header_map = ::http::header::HeaderMap::with_capacity(2usize);
        header_map.append(
            ::http::header::HeaderName::from_static("api-version"),
            ::http::header::HeaderValue::from_static(API_VERSION),
        );
        header_map.append("Authorization", authorization.to_string().try_into()?);
        let response = self
            .http_client
            .request(::http::Method::POST, url)
            .json(&body)
            .headers(header_map)
            .send()
            .await
            .map_err(|e| Error::CommunicationError(Box::new(e)))?;
        match progenitor_client::HttpResponse::status(&response).as_u16() {
            201u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(
                progenitor_client::UnexpectedResponse {
                    status: progenitor_client::HttpResponse::status(&response),
                    headers: progenitor_client::HttpResponse::headers(&response).clone(),
                },
            )),
        }
    }

    ///Sends a `GET` request to `/global/jobs`
    ///
    ///Arguments:
    /// - `authorization`: Authorization header (bearer token)
    pub async fn global_jobs<'a>(
        &'a self,
        authorization: &'a str,
    ) -> Result<ResponseValue<types::GlobalJobsResult>, Error<()>> {
        let url = format!("{}/global/jobs", self.baseurl,);
        let mut header_map = ::http::header::HeaderMap::with_capacity(2usize);
        header_map.append(
            ::http::header::HeaderName::from_static("api-version"),
            ::http::header::HeaderValue::from_static(API_VERSION),
        );
        header_map.append("Authorization", authorization.to_string().try_into()?);
        let response = self
            .http_client
            .request(::http::Method::GET, url)
            .header(
                ::http::header::ACCEPT,
                ::http::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .send()
            .await
            .map_err(|e| Error::CommunicationError(Box::new(e)))?;
        match progenitor_client::HttpResponse::status(&response).as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(
                progenitor_client::UnexpectedResponse {
                    status: progenitor_client::HttpResponse::status(&response),
                    headers: progenitor_client::HttpResponse::headers(&response).clone(),
                },
            )),
        }
    }

    ///Sends a `GET` request to `/ping`
    ///
    ///Arguments:
    /// - `authorization`: Authorization header (bearer token)
    pub async fn ping<'a>(
        &'a self,
        authorization: &'a str,
    ) -> Result<ResponseValue<types::PingResult>, Error<()>> {
        let url = format!("{}/ping", self.baseurl,);
        let mut header_map = ::http::header::HeaderMap::with_capacity(2usize);
        header_map.append(
            ::http::header::HeaderName::from_static("api-version"),
            ::http::header::HeaderValue::from_static(API_VERSION),
        );
        header_map.append("Authorization", authorization.to_string().try_into()?);
        let response = self
            .http_client
            .request(::http::Method::GET, url)
            .header(
                ::http::header::ACCEPT,
                ::http::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .send()
            .await
            .map_err(|e| Error::CommunicationError(Box::new(e)))?;
        match progenitor_client::HttpResponse::status(&response).as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(
                progenitor_client::UnexpectedResponse {
                    status: progenitor_client::HttpResponse::status(&response),
                    headers: progenitor_client::HttpResponse::headers(&response).clone(),
                },
            )),
        }
    }

    ///Sends a `POST` request to `/report/finish`
    ///
    ///Arguments:
    /// - `authorization`: Authorization header (bearer token)
    /// - `body`
    pub async fn report_finish<'a>(
        &'a self,
        authorization: &'a str,
        body: &'a types::ReportFinishBody,
    ) -> Result<ResponseValue<types::ReportResult>, Error<()>> {
        let url = format!("{}/report/finish", self.baseurl,);
        let mut header_map = ::http::header::HeaderMap::with_capacity(2usize);
        header_map.append(
            ::http::header::HeaderName::from_static("api-version"),
            ::http::header::HeaderValue::from_static(API_VERSION),
        );
        header_map.append("Authorization", authorization.to_string().try_into()?);
        let response = self
            .http_client
            .request(::http::Method::POST, url)
            .header(
                ::http::header::ACCEPT,
                ::http::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .send()
            .await
            .map_err(|e| Error::CommunicationError(Box::new(e)))?;
        match progenitor_client::HttpResponse::status(&response).as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(
                progenitor_client::UnexpectedResponse {
                    status: progenitor_client::HttpResponse::status(&response),
                    headers: progenitor_client::HttpResponse::headers(&response).clone(),
                },
            )),
        }
    }

    ///Sends a `POST` request to `/report/output`
    ///
    ///Arguments:
    /// - `authorization`: Authorization header (bearer token)
    /// - `body`
    pub async fn report_output<'a>(
        &'a self,
        authorization: &'a str,
        body: &'a types::ReportOutputBody,
    ) -> Result<ResponseValue<types::ReportResult>, Error<()>> {
        let url = format!("{}/report/output", self.baseurl,);
        let mut header_map = ::http::header::HeaderMap::with_capacity(2usize);
        header_map.append(
            ::http::header::HeaderName::from_static("api-version"),
            ::http::header::HeaderValue::from_static(API_VERSION),
        );
        header_map.append("Authorization", authorization.to_string().try_into()?);
        let response = self
            .http_client
            .request(::http::Method::POST, url)
            .header(
                ::http::header::ACCEPT,
                ::http::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .send()
            .await
            .map_err(|e| Error::CommunicationError(Box::new(e)))?;
        match progenitor_client::HttpResponse::status(&response).as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(
                progenitor_client::UnexpectedResponse {
                    status: progenitor_client::HttpResponse::status(&response),
                    headers: progenitor_client::HttpResponse::headers(&response).clone(),
                },
            )),
        }
    }

    ///Sends a `POST` request to `/report/start`
    ///
    ///Arguments:
    /// - `authorization`: Authorization header (bearer token)
    /// - `body`
    pub async fn report_start<'a>(
        &'a self,
        authorization: &'a str,
        body: &'a types::ReportStartBody,
    ) -> Result<ResponseValue<types::ReportResult>, Error<()>> {
        let url = format!("{}/report/start", self.baseurl,);
        let mut header_map = ::http::header::HeaderMap::with_capacity(2usize);
        header_map.append(
            ::http::header::HeaderName::from_static("api-version"),
            ::http::header::HeaderValue::from_static(API_VERSION),
        );
        header_map.append("Authorization", authorization.to_string().try_into()?);
        let response = self
            .http_client
            .request(::http::Method::POST, url)
            .header(
                ::http::header::ACCEPT,
                ::http::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .send()
            .await
            .map_err(|e| Error::CommunicationError(Box::new(e)))?;
        match progenitor_client::HttpResponse::status(&response).as_u16() {
            201u16 => ResponseValue::from_response(response).await,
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
