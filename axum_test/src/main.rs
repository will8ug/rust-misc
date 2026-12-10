use std::collections::HashMap;

use axum::extract::Query;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;

/// Sum of the numbers 1..=n in the Gauss form, so it can never panic or wrap.
/// `None` means the sum does not fit in an i64.
fn sum_up_to(n: i64) -> Option<i64> {
    let m = n.checked_add(1)?;
    if n % 2 == 0 {
        (n / 2).checked_mul(m)
    } else {
        n.checked_mul(m / 2)
    }
}

async fn ping() -> (StatusCode, &'static str) {
    (StatusCode::OK, "pong")
}

async fn sum(Query(params): Query<HashMap<String, String>>) -> Response {
    let total = params
        .get("n")
        .and_then(|n| n.parse::<i64>().ok())
        .filter(|&n| n > 0)
        .and_then(sum_up_to);

    match total {
        Some(total) => (StatusCode::OK, total.to_string()).into_response(),
        None => (StatusCode::BAD_REQUEST, "n must be an integer larger than 0").into_response(),
    }
}

fn app() -> Router {
    Router::new()
        .route("/ping", get(ping))
        .route("/sum", post(sum))
}

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    axum::serve(listener, app()).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn send(method: &str, uri: &str) -> (StatusCode, String) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        let response = app().oneshot(request).await.unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    #[test]
    fn sum_up_to_known_values() {
        assert_eq!(sum_up_to(1), Some(1));
        assert_eq!(sum_up_to(5), Some(15));
        assert_eq!(sum_up_to(100), Some(5050));
        assert_eq!(sum_up_to(4_000_000_000), Some(8_000_000_002_000_000_000));
    }

    #[test]
    fn sum_up_to_overflow_is_none() {
        assert_eq!(sum_up_to(i64::MAX), None);
        assert_eq!(sum_up_to(4_294_967_296), None);
    }

    #[tokio::test]
    async fn ping_returns_pong() {
        let (status, body) = send("GET", "/ping").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, "pong");
    }

    #[tokio::test]
    async fn sum_returns_total() {
        let (status, body) = send("POST", "/sum?n=5").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, "15");
    }

    #[tokio::test]
    async fn sum_rejects_non_positive_n() {
        let (status, _) = send("POST", "/sum?n=0").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let (status, _) = send("POST", "/sum?n=-3").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn sum_rejects_missing_n() {
        let (status, _) = send("POST", "/sum").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn sum_rejects_unparseable_n() {
        let (status, _) = send("POST", "/sum?n=abc").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn sum_rejects_overflowing_n() {
        let (status, _) = send("POST", "/sum?n=9223372036854775807").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
}
