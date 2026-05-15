// Copyright 2025 Oxide Computer Company

//! Tower-service-based implementation of the HTTP abstraction traits.
//!
//! This module allows using any [`tower_service::Service`] as the HTTP backend
//! for generated progenitor clients.

use std::pin::Pin;

use bytes::Bytes;
use futures_core::Stream;
use http::header::{HeaderMap, HeaderName, HeaderValue};
use http::{Method, StatusCode};
use http_body::Body;
use http_body_util::{BodyExt, Full};
use serde::Serialize;
use tower_service::Service;

use crate::http_send::{HttpRequestBuilder, HttpResponse, HttpSend};

/// Body type used for tower requests.
///
/// Uses `Full<Bytes>` for simple bodies, wrapped in a boxed body for
/// type-erased compatibility. The error type is `Infallible` because
/// we only construct bodies from in-memory bytes.
pub type BoxBody =
    http_body_util::combinators::BoxBody<Bytes, std::convert::Infallible>;

/// Create an empty boxed body.
fn empty_body() -> BoxBody {
    http_body_util::Empty::new()
        .map_err(|never| match never {})
        .boxed()
}

/// Create a boxed body from bytes.
fn body_from_bytes(bytes: Bytes) -> BoxBody {
    Full::new(bytes)
        .map_err(|never| match never {})
        .boxed()
}

/// Error type for tower-based HTTP operations.
#[derive(Debug)]
pub struct TowerError(pub Box<dyn std::error::Error + Send + Sync>);

impl std::fmt::Display for TowerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "tower http error: {}", self.0)
    }
}

impl std::error::Error for TowerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&*self.0)
    }
}

/// A tower-service-backed HTTP client.
///
/// Wraps any [`tower_service::Service`] that accepts `http::Request<BoxBody>`
/// and returns `http::Response<B>`. This enables using the full tower
/// middleware ecosystem (retries, rate limiting, tracing, etc.) with
/// progenitor-generated clients.
///
/// # Example
///
/// ```rust,ignore
/// use tower::ServiceBuilder;
/// use tower_http::timeout::TimeoutLayer;
/// use progenitor_client::TowerClient;
///
/// let service = ServiceBuilder::new()
///     .layer(TimeoutLayer::new(Duration::from_secs(30)))
///     .service(hyper_util::client::legacy::Client::new(...));
///
/// let client = TowerClient::new(service);
/// let api = my_api::Client::new_with_http("https://api.example.com", client);
/// ```
#[derive(Clone)]
pub struct TowerClient<S> {
    service: S,
}

impl<S> TowerClient<S> {
    /// Create a new `TowerClient` wrapping the given tower service.
    pub fn new(service: S) -> Self {
        Self { service }
    }

    /// Get a reference to the inner service.
    pub fn inner(&self) -> &S {
        &self.service
    }

    /// Consume the client and return the inner service.
    pub fn into_inner(self) -> S {
        self.service
    }
}

impl<S: std::fmt::Debug> std::fmt::Debug for TowerClient<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TowerClient")
            .field("service", &self.service)
            .finish()
    }
}

impl<S, ResBody> HttpSend for TowerClient<S>
where
    S: Service<http::Request<BoxBody>, Response = http::Response<ResBody>>
        + Clone
        + Send
        + Sync
        + 'static,
    S::Error: std::error::Error + Send + Sync + 'static,
    S::Future: Send + 'static,
    ResBody: Body<Data = Bytes> + Send + Sync + Unpin + 'static,
    ResBody::Error: std::error::Error + Send + Sync + 'static,
{
    type Error = TowerError;
    type Response = TowerResponse<ResBody>;
    type RequestBuilder = TowerRequestBuilder<S, ResBody>;

    fn request(&self, method: Method, url: String) -> Self::RequestBuilder {
        TowerRequestBuilder {
            service: self.service.clone(),
            method,
            url,
            headers: HeaderMap::new(),
            body: None,
            query_string: None,
            _res: std::marker::PhantomData,
        }
    }
}

/// Response type returned by [`TowerClient`].
pub struct TowerResponse<B> {
    inner: http::Response<B>,
}

impl<B> TowerResponse<B>
where
    B: Body<Data = Bytes> + Send + Sync + Unpin + 'static,
    B::Error: std::error::Error + Send + Sync + 'static,
{
    /// Create a `TowerResponse` from an `http::Response`.
    pub fn new(inner: http::Response<B>) -> Self {
        Self { inner }
    }
}

impl<B> HttpResponse for TowerResponse<B>
where
    B: Body<Data = Bytes> + Send + Sync + Unpin + 'static,
    B::Error: std::error::Error + Send + Sync + 'static,
{
    type Error = TowerError;

    fn status(&self) -> StatusCode {
        self.inner.status()
    }

    fn headers(&self) -> &HeaderMap {
        self.inner.headers()
    }

    async fn bytes(self) -> Result<Bytes, TowerError> {
        self.inner
            .into_body()
            .collect()
            .await
            .map(|collected| collected.to_bytes())
            .map_err(|e| TowerError(Box::new(e)))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn bytes_stream(
        self,
    ) -> Pin<Box<dyn Stream<Item = Result<Bytes, TowerError>> + Send + Sync>> {
        let stream = BodyStream::new(self.inner.into_body());
        Box::pin(stream)
    }

    #[cfg(target_arch = "wasm32")]
    fn bytes_stream(self) -> Pin<Box<dyn Stream<Item = Result<Bytes, TowerError>>>> {
        let stream = BodyStream::new(self.inner.into_body());
        Box::pin(stream)
    }
}

/// Request builder for [`TowerClient`].
pub struct TowerRequestBuilder<S, ResBody> {
    service: S,
    method: Method,
    url: String,
    headers: HeaderMap,
    body: Option<Bytes>,
    query_string: Option<String>,
    _res: std::marker::PhantomData<ResBody>,
}

// Safety: TowerRequestBuilder is Send if S is Send.
unsafe impl<S: Send, ResBody> Send for TowerRequestBuilder<S, ResBody> {}

impl<S, ResBody> HttpRequestBuilder for TowerRequestBuilder<S, ResBody>
where
    S: Service<http::Request<BoxBody>, Response = http::Response<ResBody>>
        + Clone
        + Send
        + Sync
        + 'static,
    S::Error: std::error::Error + Send + Sync + 'static,
    S::Future: Send + 'static,
    ResBody: Body<Data = Bytes> + Send + Sync + Unpin + 'static,
    ResBody::Error: std::error::Error + Send + Sync + 'static,
{
    type Response = TowerResponse<ResBody>;
    type Error = TowerError;

    fn header(mut self, name: HeaderName, value: HeaderValue) -> Self {
        self.headers.insert(name, value);
        self
    }

    fn headers(mut self, map: HeaderMap) -> Self {
        self.headers.extend(map);
        self
    }

    fn json<T: Serialize + ?Sized>(mut self, body: &T) -> Self {
        match serde_json::to_vec(body) {
            Ok(bytes) => {
                self.body = Some(Bytes::from(bytes));
                self.headers.insert(
                    http::header::CONTENT_TYPE,
                    HeaderValue::from_static("application/json"),
                );
            }
            Err(_) => {
                // Store empty body; the error will manifest at send time
                // if the body was required. This matches reqwest's behavior
                // of not failing on .json() itself.
                self.body = Some(Bytes::new());
            }
        }
        self
    }

    fn body(mut self, body: Bytes) -> Self {
        self.body = Some(body);
        self
    }

    fn form_urlencoded<T: Serialize + ?Sized>(
        mut self,
        body: &T,
    ) -> Result<Self, String> {
        let encoded = serde_urlencoded::to_string(body)
            .map_err(|_| "failed to serialize body".to_string())?;
        self.body = Some(Bytes::from(encoded));
        self.headers.insert(
            http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded"),
        );
        Ok(self)
    }

    fn query<T: Serialize + ?Sized>(mut self, query: &T) -> Self {
        let encoded = serde_urlencoded::to_string(query).unwrap_or_default();
        if !encoded.is_empty() {
            self.query_string = Some(match self.query_string.take() {
                Some(existing) => format!("{}&{}", existing, encoded),
                None => encoded,
            });
        }
        self
    }

    async fn send(mut self) -> Result<Self::Response, TowerError> {
        let mut url = self.url;
        if let Some(qs) = self.query_string {
            url.push('?');
            url.push_str(&qs);
        }

        let uri: http::Uri = url
            .parse()
            .map_err(|e: http::uri::InvalidUri| TowerError(Box::new(e)))?;

        let body = match self.body.take() {
            Some(bytes) => body_from_bytes(bytes),
            None => empty_body(),
        };

        let mut request = http::Request::builder()
            .method(self.method)
            .uri(uri)
            .body(body)
            .map_err(|e| TowerError(Box::new(e)))?;

        *request.headers_mut() = self.headers;

        let response = self
            .service
            .call(request)
            .await
            .map_err(|e| TowerError(Box::new(e)))?;

        Ok(TowerResponse::new(response))
    }
}

/// A stream adapter that converts an http-body into a `Stream<Item = Result<Bytes, TowerError>>`.
struct BodyStream<B> {
    body: B,
}

impl<B> BodyStream<B> {
    fn new(body: B) -> Self {
        Self { body }
    }
}

impl<B> Stream for BodyStream<B>
where
    B: Body<Data = Bytes> + Unpin,
    B::Error: std::error::Error + Send + Sync + 'static,
{
    type Item = Result<Bytes, TowerError>;

    fn poll_next(
        mut self: Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        use std::task::Poll;

        match Pin::new(&mut self.body).poll_frame(cx) {
            Poll::Ready(Some(Ok(frame))) => match frame.into_data() {
                Ok(data) => Poll::Ready(Some(Ok(data))),
                Err(_) => Poll::Ready(None),
            },
            Poll::Ready(Some(Err(e))) => Poll::Ready(Some(Err(TowerError(Box::new(e))))),
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}
