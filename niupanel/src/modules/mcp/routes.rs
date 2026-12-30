use super::{handlers, service::PanelMcpServer};
use crate::common::state::AppState;
use crate::modules::auth::middleware::{PermissionExt, token_auth_middleware};
use axum::{
    Router,
    extract::Request,
    http::{HeaderValue, Method, header},
    middleware::{self, Next},
    response::Response,
    routing::get,
};
use niupanel_common::auth::permissions::Permission;
use rmcp::{
    ServerHandler,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService,
        session::{SessionManager, local::LocalSessionManager},
    },
};
use std::sync::Arc;

pub fn create_management_router() -> Router<AppState> {
    Router::new()
        .route("/info", get(handlers::get_info))
        .require(Permission::KeyList)
}

fn build_streamable_http_config(allowed_hosts: Vec<String>) -> StreamableHttpServerConfig {
    let config = if allowed_hosts.is_empty() {
        StreamableHttpServerConfig::default().disable_allowed_hosts()
    } else {
        StreamableHttpServerConfig::default().with_allowed_hosts(allowed_hosts)
    };
    config
        .with_legacy_session_mode(false)
        .with_json_response(true)
}

fn should_normalize_accept_for_post(request: &Request) -> bool {
    if request.method() != Method::POST {
        return false;
    }

    let mut has_accept = false;
    let mut accepts_json_or_any = false;
    let mut accepts_sse = false;

    for value in request.headers().get_all(header::ACCEPT) {
        has_accept = true;
        let Ok(raw) = value.to_str() else {
            return false;
        };
        for item in raw.split(',') {
            let essence = item.split(';').next().unwrap_or_default().trim();
            if essence.eq_ignore_ascii_case("text/event-stream") {
                accepts_sse = true;
            } else if essence.eq_ignore_ascii_case("application/json") || essence == "*/*" {
                accepts_json_or_any = true;
            }
        }
    }

    !has_accept || (accepts_json_or_any && !accepts_sse)
}

async fn normalize_mcp_accept_header(mut request: Request, next: Next) -> Response {
    if should_normalize_accept_for_post(&request) {
        request.headers_mut().insert(
            header::ACCEPT,
            HeaderValue::from_static("application/json, text/event-stream"),
        );
    }
    next.run(request).await
}

fn create_streamable_http_router<State, S, M>(service: StreamableHttpService<S, M>) -> Router<State>
where
    State: Clone + Send + Sync + 'static,
    S: ServerHandler + Clone + Send + Sync + 'static,
    M: SessionManager + Send + Sync + 'static,
{
    Router::<State>::new()
        .nest_service("/mcp", service)
        .layer(middleware::from_fn(normalize_mcp_accept_header))
}

pub fn create_protocol_router(state: AppState) -> Router<AppState> {
    let server_state = state.clone();
    let allowed_hosts = niupanel_common::config::Config::global()
        .mcp_allowed_hosts
        .clone();
    let config = build_streamable_http_config(allowed_hosts);
    let service = StreamableHttpService::new(
        move || Ok(PanelMcpServer::new(server_state.clone())),
        Arc::new(LocalSessionManager::default()),
        config,
    );

    create_streamable_http_router(service)
        .layer(middleware::from_fn_with_state(state, token_auth_middleware))
}

#[cfg(test)]
mod tests {
    use super::{build_streamable_http_config, create_streamable_http_router};
    use axum::{
        Router,
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
    };
    use rmcp::{
        ServerHandler,
        model::{Implementation, ServerCapabilities, ServerConfig},
        transport::streamable_http_server::{
            StreamableHttpService, session::local::LocalSessionManager,
        },
    };
    use serde_json::{Value, json};
    use std::sync::Arc;
    use tower::ServiceExt;

    #[derive(Clone, Default)]
    struct TestMcpServer;

    impl ServerHandler for TestMcpServer {
        fn get_info(&self) -> ServerConfig {
            ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
                .with_server_info(Implementation::new("niupanel", env!("CARGO_PKG_VERSION")))
        }
    }

    fn test_router() -> Router<()> {
        let service = StreamableHttpService::new(
            || Ok(TestMcpServer),
            Arc::new(LocalSessionManager::default()),
            build_streamable_http_config(Vec::new()),
        );
        create_streamable_http_router::<(), _, _>(service)
    }

    async fn post_raw_with_headers(
        accept: Option<&str>,
        extra_headers: &[(&str, &str)],
        payload: Value,
    ) -> (StatusCode, String, Vec<u8>) {
        let mut builder = Request::builder()
            .method("POST")
            .uri("/mcp")
            .header(header::HOST, "localhost")
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(accept) = accept {
            builder = builder.header(header::ACCEPT, accept);
        }
        for (name, value) in extra_headers {
            builder = builder.header(*name, *value);
        }
        let request = builder
            .body(Body::from(payload.to_string()))
            .expect("build request");

        let response = test_router().oneshot(request).await.expect("call router");
        let status = response.status();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_string();
        let body = to_bytes(response.into_body(), 1024 * 1024)
            .await
            .expect("read body")
            .to_vec();
        (status, content_type, body)
    }

    async fn post_raw(accept: Option<&str>, payload: Value) -> (StatusCode, String, Vec<u8>) {
        post_raw_with_headers(accept, &[], payload).await
    }

    async fn post_jsonrpc_with_headers(
        accept: Option<&str>,
        extra_headers: &[(&str, &str)],
        payload: Value,
    ) -> (StatusCode, String, Value) {
        let (status, content_type, body) =
            post_raw_with_headers(accept, extra_headers, payload).await;
        let json: Value = serde_json::from_slice(&body).unwrap_or_else(|err| {
            panic!(
                "expected JSON body (status={status}, content_type={content_type}): {err}: {}",
                String::from_utf8_lossy(&body)
            )
        });
        (status, content_type, json)
    }

    async fn post_jsonrpc(accept: Option<&str>, payload: Value) -> (StatusCode, String, Value) {
        post_jsonrpc_with_headers(accept, &[], payload).await
    }

    fn initialize_payload() -> Value {
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": {
                    "name": "codex",
                    "version": "1.0.0"
                }
            }
        })
    }

    #[tokio::test]
    async fn initialize_accepts_json_only_and_returns_json_response() {
        let (status, content_type, body) =
            post_jsonrpc(Some("application/json"), initialize_payload()).await;

        assert_eq!(status, StatusCode::OK, "body={body}");
        assert!(
            content_type.starts_with("application/json"),
            "unexpected content-type: {content_type}"
        );
        assert_eq!(body["jsonrpc"], "2.0");
        assert_eq!(body["id"], 1);
        assert!(body.get("result").is_some(), "body={body}");
    }

    #[tokio::test]
    async fn initialize_accepts_json_and_sse_and_returns_json_response() {
        let (status, content_type, body) = post_jsonrpc(
            Some("application/json, text/event-stream"),
            initialize_payload(),
        )
        .await;

        assert_eq!(status, StatusCode::OK, "body={body}");
        assert!(
            content_type.starts_with("application/json"),
            "unexpected content-type: {content_type}"
        );
        assert_eq!(body["jsonrpc"], "2.0");
        assert_eq!(body["id"], 1);
        assert!(body.get("result").is_some(), "body={body}");
    }

    #[tokio::test]
    async fn tools_list_works_statelessly_without_session_id() {
        let (status, content_type, body) = post_jsonrpc(
            Some("application/json, text/event-stream"),
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/list",
                "params": {}
            }),
        )
        .await;

        assert_eq!(status, StatusCode::OK, "body={body}");
        assert!(
            content_type.starts_with("application/json"),
            "unexpected content-type: {content_type}"
        );
        assert_eq!(body["jsonrpc"], "2.0");
        assert_eq!(body["id"], 2);
        assert!(body["result"]["tools"].is_array(), "body={body}");
    }

    #[tokio::test]
    async fn post_with_text_plain_accept_is_rejected() {
        let (status, _, _) = post_raw(Some("text/plain"), initialize_payload()).await;
        assert_eq!(status, StatusCode::NOT_ACCEPTABLE);
    }

    #[tokio::test]
    async fn discover_and_tools_list_support_2026_07_28_stateless_clients() {
        let meta = json!({
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientInfo": {
                "name": "dsh-mcp-client",
                "version": "0.0.1"
            },
            "io.modelcontextprotocol/clientCapabilities": {}
        });

        let (status, content_type, body) = post_jsonrpc_with_headers(
            Some("application/json, text/event-stream"),
            &[
                ("MCP-Protocol-Version", "2026-07-28"),
                ("Mcp-Method", "server/discover"),
            ],
            json!({
                "jsonrpc": "2.0",
                "id": "server-discover-probe-1",
                "method": "server/discover",
                "params": { "_meta": meta }
            }),
        )
        .await;

        assert_eq!(status, StatusCode::OK, "body={body}");
        assert!(
            content_type.starts_with("application/json"),
            "unexpected content-type: {content_type}"
        );
        assert_eq!(body["result"]["resultType"], "complete", "body={body}");
        assert!(
            body["result"]["supportedVersions"]
                .as_array()
                .is_some_and(|versions| versions.iter().any(|v| v == "2026-07-28")),
            "body={body}"
        );
        assert!(body["result"]["ttlMs"].is_u64(), "body={body}");
        assert!(
            matches!(
                body["result"]["cacheScope"].as_str(),
                Some("private" | "public")
            ),
            "body={body}"
        );
        assert_eq!(
            body["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["name"], "niupanel",
            "body={body}"
        );

        let (status, content_type, body) = post_jsonrpc_with_headers(
            Some("application/json, text/event-stream"),
            &[
                ("MCP-Protocol-Version", "2026-07-28"),
                ("Mcp-Method", "tools/list"),
            ],
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/list",
                "params": { "_meta": meta }
            }),
        )
        .await;

        assert_eq!(status, StatusCode::OK, "body={body}");
        assert!(
            content_type.starts_with("application/json"),
            "unexpected content-type: {content_type}"
        );
        assert_eq!(body["result"]["resultType"], "complete", "body={body}");
        assert!(body["result"]["ttlMs"].is_u64(), "body={body}");
        assert!(
            matches!(
                body["result"]["cacheScope"].as_str(),
                Some("public" | "private")
            ),
            "body={body}"
        );
        assert!(body["result"]["tools"].is_array(), "body={body}");
    }
}
