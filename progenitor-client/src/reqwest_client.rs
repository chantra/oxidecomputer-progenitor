// Copyright 2025 Oxide Computer Company

//! Reqwest-based implementation of the HTTP abstraction traits.

use std::pin::Pin;

use bytes::Bytes;
use futures_core::Stream;
use http::header::{HeaderMap, HeaderName, HeaderValue};
use http::{Method, StatusCode};
use serde::Serialize;

use crate::http_send::{HttpRequestBuilder, HttpResponse, HttpSend};

/// A reqwest-backed HTTP client.
///
/// This is the default HTTP backend for generated clients. It wraps
/// [`reqwest::Client`] and implements [`HttpSend`].
#[derive(Clone, Debug)]
pub struct ReqwestClient(pub(crate) reqwest::Client);

impl ReqwestClient {
    /// Create a new `ReqwestClient` wrapping the given `reqwest::Client`.
    pub fn new(client: reqwest::Client) -> Self {
        Self(client)
    }

    /// Get a reference to the inner `reqwest::Client`.
    pub fn inner(&self) -> &reqwest::Client {
        &self.0
    }
}

impl HttpSend for ReqwestClient {
    type Error = reqwest::Error;
    type Response = reqwest::Response;
    type RequestBuilder = ReqwestRequestBuilder;

    fn request(&self, method: Method, url: String) -> Self::RequestBuilder {
        ReqwestRequestBuilder(self.0.request(method, url))
    }
}

/// A request builder wrapping [`reqwest::RequestBuilder`].
pub struct ReqwestRequestBuilder(reqwest::RequestBuilder);

impl HttpRequestBuilder for ReqwestRequestBuilder {
    type Response = reqwest::Response;
    type Error = reqwest::Error;

    fn header(self, name: HeaderName, value: HeaderValue) -> Self {
        Self(self.0.header(name, value))
    }

    fn headers(self, map: HeaderMap) -> Self {
        Self(self.0.headers(map))
    }

    fn json<T: Serialize + ?Sized>(self, body: &T) -> Self {
        Self(self.0.json(body))
    }

    fn body(self, body: Bytes) -> Self {
        Self(self.0.body(body))
    }

    fn form_urlencoded<T: Serialize + ?Sized>(
        self,
        body: &T,
    ) -> Result<Self, String> {
        let encoded = serde_urlencoded::to_string(body)
            .map_err(|_| "failed to serialize body".to_string())?;
        Ok(Self(
            self.0
                .header(
                    http::header::CONTENT_TYPE,
                    HeaderValue::from_static("application/x-www-form-urlencoded"),
                )
                .body(encoded),
        ))
    }

    fn query<T: Serialize + ?Sized>(self, query: &T) -> Self {
        Self(self.0.query(query))
    }

    async fn send(self) -> Result<Self::Response, Self::Error> {
        self.0.send().await
    }
}

impl HttpResponse for reqwest::Response {
    type Error = reqwest::Error;

    fn status(&self) -> StatusCode {
        reqwest::Response::status(self)
    }

    fn headers(&self) -> &HeaderMap {
        reqwest::Response::headers(self)
    }

    async fn bytes(self) -> Result<Bytes, Self::Error> {
        reqwest::Response::bytes(self).await
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn bytes_stream(
        self,
    ) -> Pin<Box<dyn Stream<Item = Result<Bytes, Self::Error>> + Send + Sync>> {
        Box::pin(reqwest::Response::bytes_stream(self))
    }

    #[cfg(target_arch = "wasm32")]
    fn bytes_stream(self) -> Pin<Box<dyn Stream<Item = Result<Bytes, Self::Error>>>> {
        Box::pin(reqwest::Response::bytes_stream(self))
    }
}
