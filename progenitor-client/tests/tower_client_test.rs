// Copyright 2025 Oxide Computer Company

//! Tests for the tower-based HTTP client.

#[cfg(feature = "tower")]
mod tower_tests {
    use std::convert::Infallible;
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::{Arc, Mutex};
    use std::task::{Context, Poll};

    use bytes::Bytes;
    use http::{Request, Response, StatusCode};
    use http_body_util::Full;
    use progenitor_client::{
        BoxBody, HttpRequestBuilder, HttpResponse, HttpSend, TowerClient, TowerError,
    };
    use tower_service::Service;

    /// A mock tower service that records requests and returns canned responses.
    #[derive(Clone)]
    struct MockService {
        response_status: StatusCode,
        response_body: Bytes,
        response_headers: http::header::HeaderMap,
        recorded_requests: Arc<Mutex<Vec<Request<BoxBody>>>>,
    }

    impl MockService {
        fn new(status: StatusCode, body: impl Into<Bytes>) -> Self {
            Self {
                response_status: status,
                response_body: body.into(),
                response_headers: http::header::HeaderMap::new(),
                recorded_requests: Arc::new(Mutex::new(Vec::new())),
            }
        }

        fn with_header(mut self, name: http::header::HeaderName, value: &str) -> Self {
            self.response_headers.insert(
                name,
                http::header::HeaderValue::from_str(value).unwrap(),
            );
            self
        }

        fn requests(&self) -> Vec<Request<BoxBody>> {
            // We can't clone requests with BoxBody, so we just check count
            // In practice we verify via the recorded_requests Arc
            vec![]
        }

        fn request_count(&self) -> usize {
            self.recorded_requests.lock().unwrap().len()
        }
    }

    impl Service<Request<BoxBody>> for MockService {
        type Response = Response<Full<Bytes>>;
        type Error = Infallible;
        type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

        fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
            Poll::Ready(Ok(()))
        }

        fn call(&mut self, req: Request<BoxBody>) -> Self::Future {
            self.recorded_requests.lock().unwrap().push(req);
            let status = self.response_status;
            let body = self.response_body.clone();
            let headers = self.response_headers.clone();
            Box::pin(async move {
                let mut response = Response::builder()
                    .status(status)
                    .body(Full::new(body))
                    .unwrap();
                *response.headers_mut() = headers;
                Ok(response)
            })
        }
    }

    #[tokio::test]
    async fn test_tower_client_basic_request() {
        let service = MockService::new(StatusCode::OK, r#"{"id": 1, "name": "test"}"#);
        let client = TowerClient::new(service.clone());

        let response = client
            .request(http::Method::GET, "http://example.com/api/items".to_string())
            .header(
                http::header::ACCEPT,
                http::header::HeaderValue::from_static("application/json"),
            )
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(service.request_count(), 1);
    }

    #[tokio::test]
    async fn test_tower_client_json_body() {
        let service = MockService::new(StatusCode::CREATED, r#"{"ok": true}"#);
        let client = TowerClient::new(service.clone());

        #[derive(serde::Serialize)]
        struct Body {
            name: String,
            value: u32,
        }

        let response = client
            .request(http::Method::POST, "http://example.com/api/items".to_string())
            .json(&Body {
                name: "test".to_string(),
                value: 42,
            })
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);
        assert_eq!(service.request_count(), 1);
    }

    #[tokio::test]
    async fn test_tower_client_query_params() {
        let service = MockService::new(StatusCode::OK, "[]");
        let client = TowerClient::new(service.clone());

        #[derive(serde::Serialize)]
        struct Query {
            page: u32,
            limit: u32,
        }

        let response = client
            .request(http::Method::GET, "http://example.com/api/items".to_string())
            .query(&Query { page: 1, limit: 10 })
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_tower_client_headers() {
        let service = MockService::new(StatusCode::OK, "{}");
        let client = TowerClient::new(service.clone());

        let mut headers = http::header::HeaderMap::new();
        headers.insert(
            http::header::AUTHORIZATION,
            http::header::HeaderValue::from_static("Bearer token123"),
        );

        let response = client
            .request(http::Method::GET, "http://example.com/api/items".to_string())
            .headers(headers)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_tower_client_response_bytes() {
        let body_content = b"hello world";
        let service = MockService::new(StatusCode::OK, &body_content[..]);
        let client = TowerClient::new(service);

        let response = client
            .request(http::Method::GET, "http://example.com/data".to_string())
            .send()
            .await
            .unwrap();

        let bytes = response.bytes().await.unwrap();
        assert_eq!(bytes.as_ref(), body_content);
    }

    #[tokio::test]
    async fn test_tower_client_response_headers() {
        let service = MockService::new(StatusCode::OK, "")
            .with_header(http::header::CONTENT_TYPE, "application/json");
        let client = TowerClient::new(service);

        let response = client
            .request(http::Method::GET, "http://example.com/data".to_string())
            .send()
            .await
            .unwrap();

        assert_eq!(
            response.headers().get(http::header::CONTENT_TYPE).unwrap(),
            "application/json"
        );
    }

    #[tokio::test]
    async fn test_tower_client_form_urlencoded() {
        let service = MockService::new(StatusCode::OK, "{}");
        let client = TowerClient::new(service.clone());

        #[derive(serde::Serialize)]
        struct Form {
            username: String,
            password: String,
        }

        let response = client
            .request(http::Method::POST, "http://example.com/login".to_string())
            .form_urlencoded(&Form {
                username: "user".to_string(),
                password: "pass".to_string(),
            })
            .unwrap()
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_tower_client_error_handling() {
        /// A service that always fails
        #[derive(Clone)]
        struct FailService;

        impl Service<Request<BoxBody>> for FailService {
            type Response = Response<Full<Bytes>>;
            type Error = std::io::Error;
            type Future =
                Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

            fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
                Poll::Ready(Ok(()))
            }

            fn call(&mut self, _req: Request<BoxBody>) -> Self::Future {
                Box::pin(async {
                    Err(std::io::Error::new(
                        std::io::ErrorKind::ConnectionRefused,
                        "connection refused",
                    ))
                })
            }
        }

        let client = TowerClient::new(FailService);
        let result = client
            .request(http::Method::GET, "http://example.com/fail".to_string())
            .send()
            .await;

        assert!(result.is_err());
        let err = result.err().unwrap();
        assert!(err.to_string().contains("connection refused"));
    }

    #[tokio::test]
    async fn test_tower_client_clone() {
        let service = MockService::new(StatusCode::OK, "{}");
        let client = TowerClient::new(service);
        let client2 = client.clone();

        let response = client2
            .request(http::Method::GET, "http://example.com/test".to_string())
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_tower_response_bytes() {
        let service = MockService::new(StatusCode::OK, "streaming data");
        let client = TowerClient::new(service);

        let response = client
            .request(http::Method::GET, "http://example.com/stream".to_string())
            .send()
            .await
            .unwrap();

        let bytes = HttpResponse::bytes(response).await.unwrap();
        assert_eq!(bytes.as_ref(), b"streaming data");
    }
}
