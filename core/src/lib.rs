pub mod app_manifest;\npub mod auth;
pub mod state_store;

use axum::{
    Json, Router,
    body::Body,
    extract::State,
    http::{Response, header},
    middleware,
    routing::get,
};
use serde::Serialize;
use state_store::SystemConfig;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Health {
    pub name: &'static str,
    pub version: &'static str,
    pub status: &'static str,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct SystemInfo {
    pub os_name: &'static str,
    pub core_version: &'static str,
    pub api_version: &'static str,
    pub phase: &'static str,
    pub privileged_operations_enabled: bool,
}

async fn health() -> Json<Health> {
    Json(Health {
        name: "Vernux Core",
        version: env!("CARGO_PKG_VERSION"),
        status: "ok",
    })
}

async fn system_info() -> Json<SystemInfo> {
    Json(SystemInfo {
        os_name: "Vernux OS",
        core_version: env!("CARGO_PKG_VERSION"),
        api_version: "v1",
        phase: "development",
        privileged_operations_enabled: false,
    })
}

async fn system_config(State(config): State<SystemConfig>) -> Json<SystemConfig> {
    Json(config)
}

async fn security_headers(mut response: Response<Body>) -> Response<Body> {
    let headers = response.headers_mut();
    headers.insert(
        header::CACHE_CONTROL,
        "no-store".parse().expect("static header"),
    );
    headers.insert(
        "x-content-type-options",
        "nosniff".parse().expect("static header"),
    );
    headers.insert("x-frame-options", "DENY".parse().expect("static header"));
    headers.insert(
        "referrer-policy",
        "no-referrer".parse().expect("static header"),
    );
    headers.insert(
        "cross-origin-resource-policy",
        "same-origin".parse().expect("static header"),
    );
    headers.insert(
        "content-security-policy",
        "default-src 'none'; frame-ancestors 'none'"
            .parse()
            .expect("static header"),
    );
    response
}

pub fn app(config: SystemConfig) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/system/info", get(system_info))
        .route("/v1/system/config", get(system_config))
        .with_state(config)
        .layer(middleware::map_response(security_headers))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn health_reports_development_core() {
        let Json(result) = health().await;
        assert_eq!(result.name, "Vernux Core");
        assert_eq!(result.status, "ok");
        assert!(!result.version.is_empty());
    }

    #[tokio::test]
    async fn health_route_returns_json_and_security_headers() {
        use axum::{body::to_bytes, http::Request};
        use tower::ServiceExt;

        let response = app(SystemConfig::default())
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL).unwrap(),
            "no-store"
        );
        assert_eq!(
            response.headers().get("x-content-type-options").unwrap(),
            "nosniff"
        );

        let body = to_bytes(response.into_body(), 4096).await.unwrap();
        let result: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(result["status"], "ok");
        assert_eq!(result["name"], "Vernux Core");
    }

    #[tokio::test]
    async fn config_route_returns_persisted_read_only_preferences() {
        use axum::{body::to_bytes, http::Request};
        use tower::ServiceExt;

        let config = SystemConfig {
            revision: 4,
            preferences: state_store::Preferences {
                theme: state_store::Theme::Dark,
                ..Default::default()
            },
            ..Default::default()
        };
        let response = app(config)
            .oneshot(
                Request::builder()
                    .uri("/v1/system/config")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let body = to_bytes(response.into_body(), 4096).await.unwrap();
        let result: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(result["schema_version"], 1);
        assert_eq!(result["revision"], 4);
        assert_eq!(result["preferences"]["theme"], "dark");
    }

    #[tokio::test]
    async fn unknown_routes_are_not_found() {
        use axum::http::Request;
        use tower::ServiceExt;

        let response = app(SystemConfig::default())
            .oneshot(
                Request::builder()
                    .uri("/admin")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn system_info_does_not_advertise_privileged_operations() {
        let Json(result) = system_info().await;
        assert_eq!(result.os_name, "Vernux OS");
        assert_eq!(result.api_version, "v1");
        assert_eq!(result.phase, "development");
        assert!(!result.privileged_operations_enabled);
    }
}
