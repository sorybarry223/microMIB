//! HTTP routes: `/api/health`, `/api/mib/tree`, `/api/snmp/walk`.

use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use axum::routing::{get, post};
use axum::Router;
use serde::Deserialize;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing::error;

use crate::snmp;
use crate::tree::{self, MibNode};

/// API-only router (static files are attached in `main` via `.fallback_service`).
pub fn app_router() -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/mib/tree", post(mib_tree))
        .route("/api/snmp/walk", post(walk))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
}

async fn health() -> impl IntoResponse {
    Json(serde_json::json!({ "ok": true, "service": "micromib" }))
}

#[derive(Debug, Deserialize)]
pub struct MibTreeRequest {
    pub mib_dir: String,
    pub mib_name: String,
}

#[derive(Debug, serde::Serialize)]
pub struct MibTreeResponse {
    pub tree: Option<Vec<MibNode>>,
    pub error: Option<String>,
    pub node_count: Option<usize>,
}

async fn mib_tree(Json(req): Json<MibTreeRequest>) -> impl IntoResponse {
    if req.mib_name.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(MibTreeResponse {
                tree: None,
                error: Some("mib_name is required".into()),
                node_count: None,
            }),
        );
    }

    let mib_dir = req.mib_dir;
    let mib_name = req.mib_name;
    let res = tokio::task::spawn_blocking(move || snmp::load_mib_tree(&mib_dir, &mib_name)).await;

    // spawn_blocking => io::Result from Command
    match res {
        Ok(Ok(Ok(forest))) => {
            let c = tree::count_nodes(&forest);
            (
                StatusCode::OK,
                Json(MibTreeResponse {
                    tree: Some(forest),
                    error: None,
                    node_count: Some(c),
                }),
            )
        }
        Ok(Ok(Err(stderr))) => (
            StatusCode::OK,
            Json(MibTreeResponse {
                tree: None,
                error: Some(stderr),
                node_count: None,
            }),
        ),
        Ok(Err(e)) => {
            error!("io error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(MibTreeResponse {
                    tree: None,
                    error: Some(e.to_string()),
                    node_count: None,
                }),
            )
        }
        Err(e) => {
            error!("spawn_blocking: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(MibTreeResponse {
                    tree: None,
                    error: Some(e.to_string()),
                    node_count: None,
                }),
            )
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct WalkRequest {
    pub ip: String,
    pub community: String,
    pub mib_dir: String,
    pub mib_name: String,
    pub oid: String,
}

async fn walk(
    Json(req): Json<WalkRequest>,
) -> std::result::Result<Json<snmp::CommandResult>, (StatusCode, Json<serde_json::Value>)> {
    if req.ip.trim().is_empty() || req.oid.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "ip and oid are required" })),
        ));
    }

    let ip = req.ip;
    let community = req.community;
    let mib_dir = req.mib_dir;
    let mib_name = req.mib_name;
    let oid = req.oid;

    let res = tokio::task::spawn_blocking(move || {
        snmp::snmp_walk(&ip, &community, &mib_dir, &mib_name, &oid)
    })
    .await;

    match res {
        Ok(Ok(cmd)) => Ok(Json(cmd)),
        Ok(Err(e)) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )),
    }
}
