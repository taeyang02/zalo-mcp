use crate::Gateway;
use axum::{
    Json, Router,
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use reqwest::{Client, Url, redirect::Policy};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::Read,
    net::SocketAddr,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::Path,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::sync::Semaphore;
use zeroize::Zeroizing;

const SCOPE: &str = "zalo.read";
const MAX_TOKEN: usize = 8192;
const MAX_INTROSPECTION: usize = 16 * 1024;

struct Auth {
    http: Client,
    endpoint: Url,
    issuer: String,
    resource: String,
    metadata_url: String,
    host: String,
    subject: String,
    client_id: String,
    introspection_id: String,
    introspection_secret: Zeroizing<String>,
    slots: Semaphore,
}

#[derive(Debug, Deserialize)]
struct Claims {
    active: bool,
    iss: Option<String>,
    sub: Option<String>,
    aud: Option<Value>,
    client_id: Option<String>,
    scope: Option<String>,
    exp: Option<u64>,
    nbf: Option<u64>,
    token_type: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
enum Decision {
    Allow,
    Invalid,
    Forbidden,
    Unavailable,
}

fn evaluate(claims: &Claims, auth: &Auth, now: u64) -> Decision {
    // No audience fallback to client ID, no implicit scope, no email linking.
    let audience = match &claims.aud {
        Some(Value::String(value)) => value == &auth.resource,
        Some(Value::Array(values)) => {
            values.len() == 1 && values[0].as_str() == Some(auth.resource.as_str())
        }
        _ => false,
    };
    if !claims.active
        || claims.iss.as_deref() != Some(auth.issuer.as_str())
        || !audience
        || !claims
            .token_type
            .as_deref()
            .is_some_and(|kind| kind.eq_ignore_ascii_case("bearer"))
        || claims.exp.is_none_or(|exp| exp <= now)
        || claims.nbf.is_some_and(|nbf| nbf > now)
    {
        return Decision::Invalid;
    }
    if claims.sub.as_deref() != Some(auth.subject.as_str())
        || claims.client_id.as_deref() != Some(auth.client_id.as_str())
        || !claims
            .scope
            .as_deref()
            .is_some_and(|scope| scope.split_ascii_whitespace().any(|part| part == SCOPE))
    {
        return Decision::Forbidden;
    }
    Decision::Allow
}

fn env(name: &str) -> Result<String, String> {
    let value = std::env::var(name).map_err(|_| format!("missing {name}"))?;
    if value.is_empty() || value.len() > 2048 || value.chars().any(char::is_control) {
        return Err(format!("invalid {name}"));
    }
    Ok(value)
}

fn https_url(value: &str) -> Result<Url, &'static str> {
    let url = Url::parse(value).map_err(|_| "invalid HTTPS URL")?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || url.as_str() != value
    {
        return Err("HTTPS URL must be canonical and have no credentials/query/fragment");
    }
    Ok(url)
}

fn secret_file(path: &Path) -> Result<Zeroizing<String>, &'static str> {
    if !path.is_absolute() {
        return Err("secret file path must be absolute");
    }
    let parent = path.parent().ok_or("missing secret directory")?;
    let dir = fs::symlink_metadata(parent).map_err(|_| "secret directory unavailable")?;
    let before = fs::symlink_metadata(path).map_err(|_| "secret unavailable")?;
    if !dir.is_dir()
        || dir.permissions().mode() & 0o077 != 0
        || !before.is_file()
        || before.permissions().mode() & 0o077 != 0
        || before.uid() != dir.uid()
        || before.nlink() != 1
        || before.len() > MAX_TOKEN as u64
    {
        return Err("unsafe secret file");
    }
    let file = File::open(path).map_err(|_| "secret unavailable")?;
    let after = file.metadata().map_err(|_| "secret unavailable")?;
    if before.dev() != after.dev()
        || before.ino() != after.ino()
        || !after.is_file()
        || after.permissions().mode() & 0o077 != 0
        || after.uid() != dir.uid()
        || after.nlink() != 1
    {
        return Err("unsafe secret file");
    }
    let mut raw = Zeroizing::new(String::new());
    file.take(MAX_TOKEN as u64 + 1)
        .read_to_string(&mut raw)
        .map_err(|_| "secret unavailable")?;
    let secret = raw.trim_end_matches(['\r', '\n']);
    if secret.is_empty()
        || secret.len() > MAX_TOKEN
        || !secret.bytes().all(|byte| byte.is_ascii_graphic())
    {
        return Err("invalid secret");
    }
    Ok(Zeroizing::new(secret.to_owned()))
}

impl Auth {
    fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        let issuer = env("ZALO_OAUTH_ISSUER")?;
        let issuer_url = https_url(&issuer)?;
        let resource = env("ZALO_MCP_RESOURCE")?;
        let resource_url = https_url(&resource)?;
        if resource_url.path() != "/mcp" {
            return Err("resource path must be /mcp".into());
        }
        let host = resource
            .strip_prefix("https://")
            .and_then(|value| value.strip_suffix("/mcp"))
            .ok_or("invalid resource authority")?
            .to_owned();
        let metadata_url = format!(
            "{}/.well-known/oauth-protected-resource/mcp",
            resource_url.origin().ascii_serialization()
        );
        let endpoint = https_url(&env("ZALO_OAUTH_INTROSPECTION_URL")?)?;
        if endpoint.origin() != issuer_url.origin() {
            return Err("introspection must use the configured issuer origin".into());
        }
        let introspection_id = env("ZALO_OAUTH_INTROSPECTION_CLIENT_ID")?;
        if introspection_id.contains(':') {
            return Err("invalid introspection client ID".into());
        }
        let secret = env("ZALO_OAUTH_INTROSPECTION_SECRET_FILE")?;
        Ok(Self {
            http: Client::builder()
                .https_only(true)
                .no_proxy()
                .redirect(Policy::none())
                .connect_timeout(Duration::from_secs(3))
                .timeout(Duration::from_secs(5))
                .build()?,
            endpoint,
            issuer,
            resource,
            metadata_url,
            host,
            subject: env("ZALO_OAUTH_SUBJECT")?,
            client_id: env("ZALO_OAUTH_CLIENT_ID")?,
            introspection_id,
            introspection_secret: secret_file(Path::new(&secret))?,
            slots: Semaphore::new(8),
        })
    }

    async fn verify(&self, token: &str) -> Decision {
        let result = self
            .http
            .post(self.endpoint.clone())
            .basic_auth(
                &self.introspection_id,
                Some(self.introspection_secret.as_str()),
            )
            .form(&[("token", token), ("token_type_hint", "access_token")])
            .send()
            .await;
        let Ok(mut response) = result else {
            return Decision::Unavailable;
        };
        if !response.status().is_success()
            || response
                .content_length()
                .is_some_and(|len| len > MAX_INTROSPECTION as u64)
        {
            return Decision::Unavailable;
        }
        let mut body = Zeroizing::new(Vec::new());
        loop {
            match response.chunk().await {
                Ok(Some(chunk)) if chunk.len() <= MAX_INTROSPECTION - body.len() => {
                    body.extend_from_slice(&chunk);
                }
                Ok(None) => break,
                _ => return Decision::Unavailable,
            }
        }
        let Ok(claims) = serde_json::from_slice::<Claims>(&body) else {
            return Decision::Unavailable;
        };
        let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) else {
            return Decision::Unavailable;
        };
        evaluate(&claims, self, now.as_secs())
    }
}

fn bearer(headers: &HeaderMap) -> Option<&str> {
    let mut values = headers.get_all(header::AUTHORIZATION).iter();
    let value = values.next()?.to_str().ok()?;
    if values.next().is_some() {
        return None;
    }
    let (scheme, token) = value.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer")
        || token.is_empty()
        || token.len() > MAX_TOKEN
        || !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._~+/=".contains(&b))
    {
        return None;
    }
    Some(token)
}

fn challenge(auth: &Auth, status: StatusCode, error: &str) -> Response {
    let mut response = status.into_response();
    let value = format!(
        "Bearer resource_metadata=\"{}\", scope=\"{SCOPE}\", error=\"{error}\"",
        auth.metadata_url
    );
    if let Ok(value) = HeaderValue::from_str(&value) {
        response
            .headers_mut()
            .insert(header::WWW_AUTHENTICATE, value);
    }
    response
}

async fn authorize(State(auth): State<Arc<Auth>>, request: Request, next: Next) -> Response {
    // Only a same-host reverse proxy may reach the loopback listener. Do not
    // accept forwarded identity, browser origins, cookies, or query tokens.
    if request
        .headers()
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        != Some(auth.host.as_str())
        || request.headers().contains_key(header::ORIGIN)
        || request.uri().query().is_some()
    {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let Some(token) = bearer(request.headers()) else {
        return challenge(&auth, StatusCode::UNAUTHORIZED, "invalid_token");
    };
    let Ok(_permit) = auth.slots.try_acquire() else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    match auth.verify(token).await {
        Decision::Allow => {
            let mut request = request;
            request.headers_mut().remove(header::AUTHORIZATION);
            next.run(request).await
        }
        Decision::Invalid => challenge(&auth, StatusCode::UNAUTHORIZED, "invalid_token"),
        Decision::Forbidden => challenge(&auth, StatusCode::FORBIDDEN, "insufficient_scope"),
        Decision::Unavailable => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

async fn metadata(State(auth): State<Arc<Auth>>) -> Json<Value> {
    Json(json!({
        "resource": auth.resource,
        "authorization_servers": [auth.issuer],
        "scopes_supported": [SCOPE],
        "bearer_methods_supported": ["header"],
    }))
}

async fn no_store(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn router(gateway: Gateway, auth: Arc<Auth>) -> Router {
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_allowed_hosts([auth.host.clone()])
        .enforce_origin_validation()
        .with_max_request_body_bytes(64 * 1024);
    let service = StreamableHttpService::new(
        move || Ok(gateway.clone()),
        Arc::new(LocalSessionManager::default()),
        config,
    );
    let protected = Router::new()
        .nest_service("/mcp", service)
        .route_layer(middleware::from_fn_with_state(auth.clone(), authorize));
    Router::new()
        .route("/.well-known/oauth-protected-resource/mcp", get(metadata))
        .route("/.well-known/oauth-protected-resource", get(metadata))
        .with_state(auth)
        .merge(protected)
        .layer(middleware::from_fn(no_store))
}

pub async fn serve(gateway: Gateway) -> Result<(), Box<dyn std::error::Error>> {
    let auth = Arc::new(Auth::from_env()?);
    let bind: SocketAddr = env("ZALO_HTTP_BIND")?.parse()?;
    if !bind.ip().is_loopback() || bind.port() == 0 {
        return Err("remote MCP must bind a nonzero loopback port behind TLS proxy".into());
    }
    let listener = tokio::net::TcpListener::bind(bind).await?;
    axum::serve(listener, router(gateway, auth)).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn auth() -> Auth {
        Auth {
            http: Client::new(),
            endpoint: Url::parse("https://idp.example.invalid/introspect").unwrap(),
            issuer: "https://idp.example.invalid/".into(),
            resource: "https://mcp.example.invalid/mcp".into(),
            metadata_url: "https://mcp.example.invalid/.well-known/oauth-protected-resource/mcp"
                .into(),
            host: "mcp.example.invalid".into(),
            subject: "owner-sub".into(),
            client_id: "gpt-client".into(),
            introspection_id: "resource-server".into(),
            introspection_secret: Zeroizing::new("fixture".into()),
            slots: Semaphore::new(8),
        }
    }

    fn claims() -> Value {
        json!({
            "active":true,"iss":"https://idp.example.invalid/","sub":"owner-sub",
            "aud":"https://mcp.example.invalid/mcp","client_id":"gpt-client",
            "scope":"zalo.read","exp":1000,"token_type":"Bearer"
        })
    }

    #[test]
    fn requires_exact_audience_and_active_access_token() {
        let auth = auth();
        let valid: Claims = serde_json::from_value(claims()).unwrap();
        assert_eq!(evaluate(&valid, &auth, 10), Decision::Allow);
        for (field, value) in [
            ("active", json!(false)),
            ("iss", json!("https://other.invalid/")),
            ("aud", json!("gpt-client")),
            ("aud", json!(["https://mcp.example.invalid/mcp", "other"])),
            ("exp", json!(10)),
            ("nbf", json!(11)),
            ("token_type", json!("refresh_token")),
        ] {
            let mut raw = claims();
            raw[field] = value;
            let claims = serde_json::from_value(raw).unwrap();
            assert_eq!(evaluate(&claims, &auth, 10), Decision::Invalid);
        }
        for field in ["iss", "aud", "exp", "token_type"] {
            let mut raw = claims();
            raw.as_object_mut().unwrap().remove(field);
            let claims = serde_json::from_value(raw).unwrap();
            assert_eq!(evaluate(&claims, &auth, 10), Decision::Invalid);
        }
    }

    #[test]
    fn denies_wrong_principal_client_and_scope() {
        let auth = auth();
        for (field, value) in [
            ("sub", json!("other")),
            ("client_id", json!("other")),
            ("scope", json!("zalo.write")),
            ("scope", json!("zalo.read.all")),
        ] {
            let mut raw = claims();
            raw[field] = value;
            let claims = serde_json::from_value(raw).unwrap();
            assert_eq!(evaluate(&claims, &auth, 10), Decision::Forbidden);
        }
    }

    #[test]
    fn rejects_ambiguous_or_non_bearer_headers() {
        let mut headers = HeaderMap::new();
        assert!(bearer(&headers).is_none());
        headers.insert(
            header::AUTHORIZATION,
            HeaderValue::from_static("Bearer abc"),
        );
        assert_eq!(bearer(&headers), Some("abc"));
        headers.append(
            header::AUTHORIZATION,
            HeaderValue::from_static("Bearer def"),
        );
        assert!(bearer(&headers).is_none());
        headers.insert(header::AUTHORIZATION, HeaderValue::from_static("Basic abc"));
        assert!(bearer(&headers).is_none());
    }

    #[test]
    fn canonical_https_only() {
        assert!(https_url("https://mcp.example.invalid/mcp").is_ok());
        for url in [
            "http://mcp.example.invalid/mcp",
            "https://x@y.example.invalid/mcp",
            "https://mcp.example.invalid/mcp?secret=1",
            "https://mcp.example.invalid/mcp#fragment",
        ] {
            assert!(https_url(url).is_err());
        }
    }

    #[tokio::test]
    async fn actual_http_boundary_and_mock_introspection() {
        // Mock authorization server is constructed only by this test.
        let mock = Router::new().route(
            "/introspect",
            axum::routing::post(|body: String| async move {
                if !body.split('&').any(|field| field == "token=fixture") {
                    return Json(json!({"active":false}));
                }
                let mut raw = claims();
                raw["exp"] = json!(
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_secs()
                        + 60
                );
                Json(raw)
            }),
        );
        let idp = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let idp_addr = idp.local_addr().unwrap();
        let idp_task = tokio::spawn(async move { axum::serve(idp, mock).await.unwrap() });
        let mut auth = auth();
        auth.endpoint = Url::parse(&format!("http://{idp_addr}/introspect")).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("test.sock");
        let ipc = tokio::net::UnixListener::bind(&socket).unwrap();
        let (peer, _) = tokio::net::UnixStream::pair().unwrap();
        let uid = peer.peer_cred().unwrap().uid();
        let ipc_task = tokio::spawn(async move {
            let (mut stream, _) = ipc.accept().await.unwrap();
            let request =
                zalo_ipc::read_frame::<zalo_ipc::Request>(&mut stream, zalo_ipc::MAX_REQUEST)
                    .await
                    .unwrap();
            assert_eq!(
                request,
                zalo_ipc::Request::Read {
                    account_id: "7".into(),
                    conversation_id: "8".into(),
                    offset: 0,
                    limit: 1,
                }
            );
            let reply = zalo_ipc::Reply::ok(json!({
                "source":"synthetic_fixture",
                "messages":[{"id":"m1","text":"fixture only"}]
            }));
            zalo_ipc::write_frame(&mut stream, &reply, zalo_ipc::MAX_RESPONSE)
                .await
                .unwrap();
        });
        let gateway = Gateway {
            socket,
            daemon_uid: uid,
            account: "7".into(),
            allowed: vec!["8".into()],
            policy: zalo_policy::Policy::new(vec!["8".into()]),
        };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = router(gateway, Arc::new(auth));
        let task = tokio::spawn(async move { axum::serve(listener, server).await.unwrap() });
        let client = Client::builder().no_proxy().build().unwrap();
        let url = format!("http://{address}/mcp");
        let response = client
            .post(&url)
            .header(header::HOST, "mcp.example.invalid")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(response.headers().contains_key(header::WWW_AUTHENTICATE));
        let response = client
            .post(&url)
            .header(header::HOST, "wrong.invalid")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let response = client
            .post(&url)
            .header(header::HOST, "mcp.example.invalid")
            .header(header::ORIGIN, "https://wrong.invalid")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let response = client
            .post(&url)
            .header(header::HOST, "mcp.example.invalid")
            .bearer_auth("fixture")
            .header(header::ACCEPT, "application/json, text/event-stream")
            .header(header::CONTENT_TYPE, "application/json")
            .body(
                json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
                    "protocolVersion":"2025-11-25","capabilities":{},
                    "clientInfo":{"name":"test","version":"1"}
                }})
                .to_string(),
            )
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = response.bytes().await.unwrap();
        assert!(String::from_utf8_lossy(&body).contains("protocolVersion"));
        let metadata = client
            .get(format!(
                "http://{address}/.well-known/oauth-protected-resource/mcp"
            ))
            .send()
            .await
            .unwrap();
        assert_eq!(metadata.status(), StatusCode::OK);
        let metadata: Value = serde_json::from_slice(&metadata.bytes().await.unwrap()).unwrap();
        assert_eq!(metadata["resource"], "https://mcp.example.invalid/mcp");
        let send = |method: &str, params: Value, token: &str| {
            client
                .post(&url)
                .header(header::HOST, "mcp.example.invalid")
                .bearer_auth(token)
                .header(header::ACCEPT, "application/json, text/event-stream")
                .header(header::CONTENT_TYPE, "application/json")
                .header("MCP-Protocol-Version", "2025-11-25")
                .body(json!({"jsonrpc":"2.0","id":2,"method":method,"params":params}).to_string())
                .send()
        };
        let revoked = send("tools/list", json!({}), "revoked").await.unwrap();
        assert_eq!(revoked.status(), StatusCode::UNAUTHORIZED);
        let tools = send("tools/list", json!({}), "fixture").await.unwrap();
        assert_eq!(tools.status(), StatusCode::OK);
        let tools = tools.bytes().await.unwrap();
        assert!(String::from_utf8_lossy(&tools).contains("zalo_read_messages"));
        let denied = send(
            "tools/call",
            json!({"name":"zalo_read_messages","arguments":{"conversation_id":"9","limit":1}}),
            "fixture",
        )
        .await
        .unwrap();
        assert_eq!(denied.status(), StatusCode::OK);
        let denied = denied.bytes().await.unwrap();
        assert!(String::from_utf8_lossy(&denied).contains("access_denied"));
        let allowed = send(
            "tools/call",
            json!({"name":"zalo_read_messages","arguments":{"conversation_id":"8","limit":1}}),
            "fixture",
        )
        .await
        .unwrap();
        assert_eq!(allowed.status(), StatusCode::OK);
        let allowed = allowed.bytes().await.unwrap();
        assert!(String::from_utf8_lossy(&allowed).contains("fixture only"));
        tokio::time::timeout(Duration::from_secs(5), ipc_task)
            .await
            .unwrap()
            .unwrap();
        task.abort();
        idp_task.abort();
    }
}
