use reqwest_cookie_store::CookieStoreMutex;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use ui::common::{error_key, is_certificate_error, is_offline_error};

const READ_TIMEOUT: Duration = Duration::from_millis(700);

fn client() -> reqwest::Client {
    super::http_client(Arc::new(CookieStoreMutex::default()), READ_TIMEOUT)
}

const SIGNED_OUT: &str = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 4\r\n\r\nnull";

async fn answering(answers: Vec<&'static str>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    tokio::spawn(async move {
        let mut held = Vec::new();
        for answer in answers {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buf = [0u8; 8192];
            assert!(stream.read(&mut buf).await.unwrap() > 0);
            stream.write_all(answer.as_bytes()).await.unwrap();
            if answer.contains("Connection: close") {
                stream.shutdown().await.unwrap();
            }
            held.push(stream);
        }
        std::future::pending::<()>().await;
    });
    base
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_cut_or_never_coming_reads_as_offline() {
    let base = answering(vec![
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 500\r\nConnection: close\r\n\r\n{\"id\":",
        "HTTP/1.1 500 Internal Server Error\r\nContent-Length: 500\r\nConnection: close\r\n\r\n{\"mess",
        "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n4\r\n{\"id\r\n",
        "",
        "HTTP/1.1 200 OK\r\nContent-Length: 500\r\n\r\n{\"id\":",
        SIGNED_OUT,
        SIGNED_OUT,
        SIGNED_OUT,
    ])
    .await;
    dioxus::fullstack::set_server_url(base.leak());
    assert!(dioxus::fullstack::GLOBAL_REQUEST_CLIENT.set(client()).is_ok());

    for fault in ["cut body", "cut body of a 500", "cut chunked body", "no answer", "body that stops"] {
        let started = Instant::now();
        let e = api::auth::auth_controller::me().await.expect_err(fault);
        println!("{fault}: {e:?} after {:?}", started.elapsed());
        assert!(is_offline_error(&e), "{fault}: {e:?}");
        assert!(!is_certificate_error(&e), "{fault}: {e:?}");
        assert_eq!(error_key(&e), "error-network", "{fault}");
        assert!(started.elapsed() < READ_TIMEOUT * 4, "{fault}: {:?}", started.elapsed());
    }

    // Each server connection answers once, then says nothing, as one a network dropped does.
    let me = api::auth::auth_controller::me;
    assert!(me().await.is_ok());
    assert!(is_offline_error(&me().await.expect_err("the kept connection is dead")));
    assert!(me().await.is_ok());
    *dioxus::fullstack::RENEWED_REQUEST_CLIENT.write().unwrap() = Some(client());
    assert!(me().await.is_ok(), "a renewed client does not use it");
}

/// reqwest's read timer starts when the request is sent and is not reset by the bytes that go up, so
/// the limit also bounds a slow upload.
#[tokio::test(flavor = "multi_thread")]
async fn the_read_timeout_counts_a_slow_upload_until_the_first_answer() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let received = Arc::new(AtomicUsize::new(0));
    let server = received.clone();
    tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut buf = vec![0u8; 64 * 1024];
        while let Ok(n @ 1..) = stream.read(&mut buf).await {
            server.fetch_add(n, Ordering::Relaxed);
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    });
    const SIZE: usize = 64 << 20;
    let started = Instant::now();
    let e = client().post(url).body(vec![0u8; SIZE]).send().await.expect_err("a slow upload");
    let received = received.load(Ordering::Relaxed);
    assert!(e.is_timeout(), "{e:?}");
    assert!(started.elapsed() >= READ_TIMEOUT && started.elapsed() < READ_TIMEOUT * 4, "{:?}", started.elapsed());
    assert!(received > 0 && received < SIZE, "bytes were still going up: {received}");
}

fn tls_server(certificate: &'static [u8]) -> String {
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(certificate)],
            PrivateKeyDer::try_from(include_bytes!("fixtures/localhost.key.der").as_slice()).unwrap(),
        )
        .unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("https://localhost:{}", listener.local_addr().unwrap().port());
    std::thread::spawn(move || {
        let config = Arc::new(config);
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut tls = rustls::ServerConnection::new(config.clone()).unwrap();
            while tls.is_handshaking() && tls.complete_io(&mut stream).is_ok() {}
        }
    });
    url
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refused_certificate_is_told_from_no_connection() {
    let client = super::http_client(Arc::new(CookieStoreMutex::default()), Duration::from_secs(60));
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let cases = [
        ("expired", tls_server(include_bytes!("fixtures/expired.der")), true),
        ("not yet valid", tls_server(include_bytes!("fixtures/not_yet_valid.der")), true),
        ("unknown issuer", tls_server(include_bytes!("fixtures/unknown_issuer.der")), true),
        ("nothing listens", format!("https://{closed}"), false),
    ];
    for (case, url, refused) in cases {
        let sent = client.get(&url).send().await.expect_err(case);
        let e = dioxus::fullstack::reqwest_response_to_serverfn_err(sent);
        println!("{case}: {e:?}");
        assert_eq!(is_certificate_error(&e), refused, "{case}: {e:?}");
        assert!(is_offline_error(&e), "{case}: {e:?}");
    }
}
