//! The Tricount import's fetch on the phone (backlog 25.20), so the link never reaches Counted's
//! server. A client of its own: the global one carries Counted's cookie jar and app-version header.

use api::tricount::tricount_models::TricountRegistry;
use api::tricount::tricount_request::{self as bunq, MAX_BODY_BYTES};
use dioxus::fullstack::RequestError;
use dioxus::prelude::ServerFnError;

pub(crate) fn client() -> Result<reqwest::Client, String> {
    let config = super::tls_config().map_err(|e| e.to_string())?;
    if !super::offers_hybrid_first(config.crypto_provider()) {
        return Err("the TLS config does not offer X25519MLKEM768 first".into());
    }
    reqwest::Client::builder()
        .use_preconfigured_tls(config)
        .connect_timeout(std::time::Duration::from_secs(3))
        .timeout(std::time::Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| e.to_string())
}

fn internal(what: &str, e: impl std::fmt::Display) -> ServerFnError {
    tracing::error!("Tricount import: {what}: {e}");
    ServerFnError::ServerError { message: shared::errors::INTERNAL.into(), code: 500, details: None }
}

fn unreachable(e: reqwest::Error) -> ServerFnError {
    ServerFnError::Request(RequestError::Request(e.without_url().to_string()))
}

fn with_headers(mut request: reqwest::RequestBuilder, headers: Vec<(&'static str, String)>) -> reqwest::RequestBuilder {
    for (name, value) in headers {
        request = request.header(name, value);
    }
    request
}

async fn read_ok(mut resp: reqwest::Response) -> Result<String, ServerFnError> {
    if !resp.status().is_success() {
        tracing::warn!("Tricount refused the import ({})", resp.status());
        return Err(ServerFnError::ServerError { message: shared::errors::TRICOUNT_NOT_FOUND.into(), code: 404, details: None });
    }
    let mut body = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(unreachable)? {
        if body.len() + chunk.len() > MAX_BODY_BYTES {
            return Err(internal("read", format!("over {MAX_BODY_BYTES} bytes")));
        }
        body.extend_from_slice(&chunk);
    }
    String::from_utf8(body).map_err(|e| internal("decode", e))
}

pub(crate) async fn fetch(client: &reqwest::Client, base: &str, link: &str) -> Result<TricountRegistry, ServerFnError> {
    let key = bunq::extract_tricount_key(link);
    let app_uuid = uuid::Uuid::new_v4().to_string();
    let public_key_pem = tokio::task::spawn_blocking(bunq::session_public_key_pem)
        .await
        .map_err(|e| internal("keygen", e))?
        .map_err(|e| internal("keygen", e))?;

    let resp = with_headers(client.post(bunq::installation_url(base)), bunq::installation_headers(&app_uuid))
        .json(&bunq::installation_body(&app_uuid, &public_key_pem))
        .send()
        .await
        .map_err(unreachable)?;
    let session = bunq::parse_session(&read_ok(resp).await?).map_err(|e| internal("session", e))?;

    let resp = with_headers(client.get(bunq::registry_url(base, session.user_id)), bunq::registry_headers(&app_uuid, &session.token))
        .query(&[(bunq::REGISTRY_KEY_PARAM, key.as_str())])
        .send()
        .await
        .map_err(unreachable)?;
    bunq::parse_registry(&read_ok(resp).await?).map_err(|e| internal("registry", e))
}

#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
pub(crate) fn install() {
    ui::projects::import_tricount::set_device_fetch(std::sync::Arc::new(|link: String| {
        Box::pin(async move {
            let client = client().map_err(|e| internal("client", e))?;
            fetch(&client, bunq::API_BASE, &link).await
        })
    }));
}

#[cfg(test)]
mod tests {
    use api::tricount::tricount_request::USER_AGENT;
    use rustls::NamedGroup;
    use std::collections::HashMap;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};

    struct Seen {
        line: String,
        headers: HashMap<String, Vec<String>>,
        body: String,
    }

    impl Seen {
        fn header(&self, name: &str) -> Option<&str> {
            self.headers.get(name).map(|values| values[0].as_str())
        }
    }

    async fn read_request(stream: &mut TcpStream) -> Seen {
        let mut raw = Vec::new();
        let mut buf = [0u8; 8192];
        let head_end = loop {
            let n = stream.read(&mut buf).await.unwrap();
            assert!(n > 0, "closed before the request ended");
            raw.extend_from_slice(&buf[..n]);
            if let Some(i) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                break i + 4;
            }
        };
        let head = String::from_utf8(raw[..head_end].to_vec()).unwrap();
        let mut lines = head.split("\r\n");
        let line = lines.next().unwrap().to_string();
        let mut headers: HashMap<String, Vec<String>> = HashMap::new();
        for l in lines.filter(|l| !l.is_empty()) {
            let (name, value) = l.split_once(':').unwrap();
            headers.entry(name.trim().to_ascii_lowercase()).or_default().push(value.trim().to_string());
        }
        let length: usize = headers.get("content-length").map(|v| v[0].parse().unwrap()).unwrap_or(0);
        while raw.len() < head_end + length {
            let n = stream.read(&mut buf).await.unwrap();
            raw.extend_from_slice(&buf[..n]);
        }
        Seen { line, headers, body: String::from_utf8(raw[head_end..head_end + length].to_vec()).unwrap() }
    }

    async fn answer(stream: &mut TcpStream, body: &str) {
        let reply = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        stream.write_all(reply.as_bytes()).await.unwrap();
        stream.shutdown().await.unwrap();
    }

    async fn fake_bunq(listener: TcpListener) -> (Seen, Seen) {
        let (mut stream, _) = listener.accept().await.unwrap();
        let installation = read_request(&mut stream).await;
        answer(&mut stream, r#"{"Response":[{"Id":{"id":7}},{"Token":{"token":"session-token"}},{"UserRegistryAnonymous":{"id":42}}]}"#).await;
        let (mut stream, _) = listener.accept().await.unwrap();
        let registry = read_request(&mut stream).await;
        answer(&mut stream, r#"{"Response":[{"Registry":{"title":"Ski","currency":"EUR","memberships":[],"all_registry_entry":[]}}]}"#).await;
        (installation, registry)
    }

    fn assert_nothing_of_counted(seen: &Seen) {
        assert_eq!(seen.header("cookie"), None, "{}", seen.line);
        assert_eq!(seen.header(api::app_version::HEADER), None, "{}", seen.line);
        assert_eq!(seen.headers.get("user-agent").map(Vec::len), Some(1), "{}", seen.line);
        assert_eq!(seen.header("user-agent"), Some(USER_AGENT), "{}", seen.line);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_device_fetch_sends_what_bunq_checks_and_nothing_of_counted() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
        let bunq = tokio::spawn(fake_bunq(listener));
        let client = super::client().expect("the Tricount client");
        let registry = super::fetch(&client, &base, "https://tricount.com/AbC123/").await.expect("the registry");
        let (installation, fetch) = bunq.await.unwrap();

        assert_eq!(registry.title, "Ski");

        assert_eq!(installation.line, "POST /v1/session-registry-installation HTTP/1.1");
        assert_nothing_of_counted(&installation);
        let app_id = installation.header("app-id").expect("app-id").to_string();
        assert!(uuid::Uuid::parse_str(&app_id).is_ok(), "{app_id}");
        let first_request_id = installation.header("x-bunq-client-request-id").expect("a request id").to_string();
        let body: serde_json::Value = serde_json::from_str(&installation.body).unwrap();
        assert_eq!(body["app_installation_uuid"], app_id.as_str());
        assert_eq!(body["device_description"], "Android");
        assert!(body["client_public_key"].as_str().unwrap().starts_with("-----BEGIN PUBLIC KEY-----"), "{body}");
        assert_eq!(body.as_object().unwrap().len(), 3, "{body}");

        assert_eq!(fetch.line, "GET /v1/user/42/registry?public_identifier_token=AbC123 HTTP/1.1");
        assert_nothing_of_counted(&fetch);
        assert_eq!(fetch.header("app-id"), Some(app_id.as_str()));
        assert_eq!(fetch.header("x-bunq-client-authentication"), Some("session-token"));
        let second_request_id = fetch.header("x-bunq-client-request-id").expect("a request id");
        assert_ne!(second_request_id, first_request_id);
        assert_eq!(fetch.body, "");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_refused_link_reads_as_tricount_not_found() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
        let bunq = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            read_request(&mut stream).await;
            let reply = "HTTP/1.1 400 Bad Request\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}";
            stream.write_all(reply.as_bytes()).await.unwrap();
        });
        let client = super::client().expect("the Tricount client");
        let refused = super::fetch(&client, &base, "AbC123").await.expect_err("refused");
        bunq.await.unwrap();
        assert!(
            matches!(&refused, dioxus::prelude::ServerFnError::ServerError { message, code: 404, .. } if message == shared::errors::TRICOUNT_NOT_FOUND),
            "{refused:?}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_tricount_client_offers_the_post_quantum_hybrid_first() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("https://127.0.0.1:{}/", listener.local_addr().unwrap().port());
        let client = super::client().expect("the Tricount client");
        let request = tokio::spawn(async move { client.get(url).send().await });
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut acceptor = rustls::server::Acceptor::default();
        let mut buf = [0u8; 4096];
        let offered = loop {
            let n = stream.read(&mut buf).await.unwrap();
            assert!(n > 0, "closed before a ClientHello");
            acceptor.read_tls(&mut &buf[..n]).unwrap();
            if let Some(accepted) = acceptor.accept().map_err(|(e, _)| e).unwrap() {
                break accepted.client_hello().named_groups().unwrap_or_default().to_vec();
            }
        };
        request.abort();
        println!("tricount client: {offered:?}");
        assert_eq!(offered, [NamedGroup::X25519MLKEM768, NamedGroup::secp384r1, NamedGroup::X25519, NamedGroup::secp256r1]);
    }
}
