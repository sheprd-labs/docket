use axum::routing::get;
use axum::{Json, Router};
use docket_protocol::PROTOCOL_VERSION;
use serde::{Deserialize, Serialize};

/// Health and protocol metadata returned by `/healthz`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub protocol_version: u32,
    pub version: &'static str,
}

/// Builds the HTTP/WebSocket router for `docketd`.
pub fn router() -> Router {
    Router::new().route("/healthz", get(healthz))
}

async fn healthz() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        protocol_version: PROTOCOL_VERSION,
        version: env!("CARGO_PKG_VERSION"),
    })
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    use super::*;

    #[tokio::test]
    async fn healthz_returns_protocol_version() -> Result<(), Box<dyn std::error::Error>> {
        let response = router()
            .oneshot(Request::builder().uri("/healthz").body(Body::empty())?)
            .await?;

        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), 4096).await?;
        let parsed: serde_json::Value = serde_json::from_slice(&bytes)?;
        assert_eq!(parsed["status"], "ok");
        assert_eq!(parsed["protocol_version"], PROTOCOL_VERSION);
        Ok(())
    }
}
