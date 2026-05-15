// Copyright 2025 Oxide Computer Company

//! Core HTTP abstraction traits for progenitor clients.
//!
//! These traits allow generated clients to work with different HTTP backends
//! (reqwest, tower services, etc.) through a unified interface.

use std::future::Future;
use std::pin::Pin;

use bytes::Bytes;
use futures_core::Stream;
use http::header::{HeaderMap, HeaderName, HeaderValue};
use http::{Method, StatusCode};
use serde::Serialize;

/// Trait abstracting HTTP request execution.
///
/// Implement this trait to provide a custom HTTP backend for generated clients.
/// The `reqwest` feature provides [`ReqwestClient`](super::ReqwestClient) and
/// the `tower` feature provides [`TowerClient`](super::TowerClient).
pub trait HttpSend: Clone + Send + Sync + 'static {
    /// The error type returned by this HTTP client.
    type Error: std::error::Error + Send + Sync + 'static;

    /// The response type returned by this HTTP client.
    type Response: HttpResponse + Send;

    /// The request builder type used to construct requests.
    type RequestBuilder: HttpRequestBuilder<Response = Self::Response, Error = Self::Error>;

    /// Create a new request builder for the given HTTP method and URL.
    fn request(&self, method: Method, url: String) -> Self::RequestBuilder;
}

/// Trait abstracting an HTTP response.
///
/// This provides a common interface over response types from different HTTP
/// backends.
pub trait HttpResponse: Sized {
    /// The error type for body operations.
    type Error: std::error::Error + Send + Sync + 'static;

    /// Get the HTTP status code.
    fn status(&self) -> StatusCode;

    /// Get the response headers.
    fn headers(&self) -> &HeaderMap;

    /// Consume the response and collect the full body as bytes.
    fn bytes(self) -> impl Future<Output = Result<Bytes, Self::Error>> + Send;

    /// Consume the response and return a stream of body chunks.
    #[cfg(not(target_arch = "wasm32"))]
    fn bytes_stream(
        self,
    ) -> Pin<Box<dyn Stream<Item = Result<Bytes, Self::Error>> + Send + Sync>>;

    /// Consume the response and return a stream of body chunks (WASM version).
    #[cfg(target_arch = "wasm32")]
    fn bytes_stream(self) -> Pin<Box<dyn Stream<Item = Result<Bytes, Self::Error>>>>;
}

/// Trait abstracting HTTP request building.
///
/// This provides a common interface for constructing HTTP requests across
/// different backends.
pub trait HttpRequestBuilder: Sized + Send {
    /// The response type produced by sending this request.
    type Response: HttpResponse + Send;

    /// The error type for send operations.
    type Error: std::error::Error + Send + Sync + 'static;

    /// Add a single header to the request.
    fn header(self, name: HeaderName, value: HeaderValue) -> Self;

    /// Add multiple headers to the request.
    fn headers(self, map: HeaderMap) -> Self;

    /// Set the request body as JSON.
    fn json<T: Serialize + ?Sized>(self, body: &T) -> Self;

    /// Set the request body as raw bytes.
    fn body(self, body: Bytes) -> Self;

    /// Set the request body as form-urlencoded.
    fn form_urlencoded<T: Serialize + ?Sized>(
        self,
        body: &T,
    ) -> Result<Self, String>;

    /// Add query parameters to the request URL.
    fn query<T: Serialize + ?Sized>(self, query: &T) -> Self;

    /// Send the request and return the response.
    fn send(self) -> impl Future<Output = Result<Self::Response, Self::Error>> + Send;
}
