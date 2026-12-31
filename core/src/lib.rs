pub mod app_manifest;

use axum::{
    Json, Router,
    body::Body,
    http::{Request, Response, header},
    middleware::{self, Next},
    routing::get,
};
use serde::Serialize;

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

async fn security_headers(request: Request<Body>, next: Next) -> Response<Body> {
    let mut response = next.run(request).await;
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

pub fn app() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/system/info", get(system_info))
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
    async fn system_info_does_not_advertise_privileged_operations() {
        let Json(result) = system_info().await;
        assert_eq!(result.os_name, "Vernux OS");
        assert_eq!(result.api_version, "v1");
        assert_eq!(result.phase, "development");
        assert!(!result.privileged_operations_enabled);
    }
}
