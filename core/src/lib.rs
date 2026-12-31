pub mod app_manifest;
pub mod auth;
pub mod identity;
pub mod state_store;

use std::sync::Arc;

use auth::{AuthenticatedUser, SessionManager};

use axum::{
    Json, Router,
    body::Body,
    extract::{Request, State},
    http::{Response, StatusCode, header},
    middleware,
    response::IntoResponse,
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

async fn session_identity(
    axum::Extension(user): axum::Extension<AuthenticatedUser>,
) -> Json<AuthenticatedUser> {
    Json(user)
}

async fn require_bearer(
    State(sessions): State<Arc<SessionManager>>,
    mut request: Request,
    next: middleware::Next,
) -> Response<Body> {
    let authorization = request.headers().get_all(header::AUTHORIZATION);
    if authorization.iter().count() != 1 {
        return unauthorized();
    }

    let Ok(value) = authorization.iter().next().expect("one header").to_str() else {
        return unauthorized();
    };
    let Some(token) = value.strip_prefix("Bearer ") else {
        return unauthorized();
    };
    if token.is_empty() || token.bytes().any(|byte| byte.is_ascii_whitespace()) {
        return unauthorized();
    }

    let Some(user) = sessions.validate(token) else {
        return unauthorized();
    };

    request.extensions_mut().insert(user);
    next.run(request).await
}

fn unauthorized() -> Response<Body> {
    let mut response = StatusCode::UNAUTHORIZED.into_response();
    response.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        header::HeaderValue::from_static("Bearer realm=\"vernux-core\""),
    );
    response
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

pub fn app(config: SystemConfig, sessions: Arc<SessionManager>) -> Router {
    let protected: Router<SystemConfig> = Router::new()
        .route("/v1/session/whoami", get(session_identity))
        .route_layer(middleware::from_fn_with_state(sessions, require_bearer));

    Router::new()
        .route("/health", get(health))
        .route("/v1/system/info", get(system_info))
        .route("/v1/system/config", get(system_config))
        .merge(protected)
        .with_state(config)
        .layer(middleware::map_response(security_headers))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    use axum::{body::to_bytes, http::Request};
    use tower::ServiceExt;

    fn test_sessions() -> Arc<SessionManager> {
        Arc::new(SessionManager::new(Duration::from_secs(60)).unwrap())
    }

    async fn whoami(sessions: Arc<SessionManager>, authorization: Option<&str>) -> Response<Body> {
        let mut request = Request::builder().uri("/v1/session/whoami");
        if let Some(value) = authorization {
            request = request.header(header::AUTHORIZATION, value);
        }
        app(SystemConfig::default(), sessions)
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn health_reports_development_core() {
        let Json(result) = health().await;
        assert_eq!(result.name, "Vernux Core");
        assert_eq!(result.status, "ok");
        assert!(!result.version.is_empty());
    }

    #[tokio::test]
    async fn health_route_returns_json_and_security_headers() {
        let response = app(SystemConfig::default(), test_sessions())
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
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
        let config = SystemConfig {
            revision: 4,
            preferences: state_store::Preferences {
                theme: state_store::Theme::Dark,
                ..Default::default()
            },
            ..Default::default()
        };
        let response = app(config, test_sessions())
            .oneshot(
                Request::builder()
                    .uri("/v1/system/config")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 4096).await.unwrap();
        let result: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(result["schema_version"], 1);
        assert_eq!(result["revision"], 4);
        assert_eq!(result["preferences"]["theme"], "dark");
    }

    #[tokio::test]
    async fn protected_route_rejects_missing_and_malformed_credentials() {
        let sessions = test_sessions();

        let missing = whoami(sessions.clone(), None).await;
        assert_eq!(missing.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            missing.headers().get(header::WWW_AUTHENTICATE).unwrap(),
            "Bearer realm=\"vernux-core\""
        );

        for value in ["Basic abc", "Bearer ", "Bearer bad token", "Bearer invalid"] {
            let response = whoami(sessions.clone(), Some(value)).await;
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{value}");
        }
    }

    #[tokio::test]
    async fn protected_route_accepts_valid_token_and_returns_identity() {
        let sessions = test_sessions();
        let token = sessions.create("test-user").unwrap();
        let response = whoami(sessions, Some(&format!("Bearer {token}"))).await;

        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 4096).await.unwrap();
        let result: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(result["user_id"], "test-user");
    }

    #[tokio::test]
    async fn protected_route_rejects_revoked_token() {
        let sessions = test_sessions();
        let token = sessions.create("test-user").unwrap();
        assert!(sessions.revoke(&token));

        let response = whoami(sessions, Some(&format!("Bearer {token}"))).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn duplicate_authorization_headers_are_rejected() {
        let sessions = test_sessions();
        let token = sessions.create("test-user").unwrap();
        let request = Request::builder()
            .uri("/v1/session/whoami")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap();
        let response = app(SystemConfig::default(), sessions)
            .oneshot(request)
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn unknown_routes_are_not_found() {
        let response = app(SystemConfig::default(), test_sessions())
            .oneshot(
                Request::builder()
                    .uri("/admin")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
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
