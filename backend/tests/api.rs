//! HTTP integration tests (no Net-SNMP required for `/api/health`).

use axum::body::Body;
use axum::http::Request;
use http_body_util::BodyExt;
use tower::ServiceExt;
use micromib::app_router;

#[tokio::test]
async fn get_health() {
    let app = app_router();
    let res = app
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("response");
    assert_eq!(res.status(), 200);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v.get("ok"), Some(&serde_json::Value::Bool(true)));
}

#[tokio::test]
async fn bad_request_mib_tree_missing_name() {
    let app = app_router();
    let body = serde_json::json!({ "mib_dir": "/tmp", "mib_name": "   " });
    let res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/mib/tree")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), 400);
}
