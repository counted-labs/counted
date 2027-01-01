use super::*;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::future::Future;
use std::task::{Context, Poll, Waker};

/// nginx.conf's `req_limit`: 10 r/s, `burst=30 nodelay`, `limit_req_status 429`, counted as
/// `ngx_http_limit_req_module.c` and e2e/web/src/rate-limit.ts count it.
const NGINX_PER_MS: f64 = 10.0 / 1_000.0;
const NGINX_BURST: f64 = 30.0;

/// A rotation server behind nginx, on a clock that only moves when a request takes its latency or
/// the scan pauses.
struct Nginx {
    clock: Cell<i64>,
    latency_ms: i64,
    bucket: Cell<Option<(f64, i64)>>,
    rows: BTreeMap<String, Vec<RotationRow>>,
    sent: Cell<usize>,
    refused: Cell<usize>,
    staged: Cell<usize>,
    staged_project: RefCell<Option<shared::EncryptedPair>>,
    refuse: fn(usize) -> bool,
}

fn too_many_requests() -> ServerFnError {
    ServerFnError::ServerError {
        message: "HTTP 429: <html><head><title>429 Too Many Requests</title></head></html>".into(),
        code: 429,
        details: None,
    }
}

impl Nginx {
    fn new(k1: &[u8; 32], sizes: &[(&str, usize)], latency_ms: i64) -> Self {
        let mut rows = BTreeMap::new();
        for (table, count) in sizes {
            let plain = if *table == "projects" { r#"{"name":"T"}"# } else { "{}" };
            let table_rows = (0..*count)
                .map(|i| RotationRow { id: format!("{i:08}"), payload: encrypt(k1, plain).unwrap() })
                .collect();
            rows.insert(table.to_string(), table_rows);
        }
        Nginx {
            clock: Cell::new(0),
            latency_ms,
            bucket: Cell::new(None),
            rows,
            sent: Cell::new(0),
            refused: Cell::new(0),
            staged: Cell::new(0),
            staged_project: RefCell::new(None),
            refuse: |_| false,
        }
    }

    fn admit(&self) -> Result<(), ServerFnError> {
        let n = self.sent.get();
        self.sent.set(n + 1);
        let now = self.clock.get();
        self.clock.set(now + self.latency_ms);
        let excess = self.bucket.get().map_or(0.0, |(excess, at)| (excess - (now - at) as f64 * NGINX_PER_MS).max(0.0) + 1.0);
        if excess > NGINX_BURST || (self.refuse)(n) {
            self.refused.set(self.refused.get() + 1);
            return Err(too_many_requests());
        }
        self.bucket.set(Some((excess, now)));
        Ok(())
    }
}

impl ScanCalls for Nginx {
    fn now_ms(&self) -> i64 {
        self.clock.get()
    }
    async fn pause(&self, ms: u32) {
        self.clock.set(self.clock.get() + ms as i64);
    }
    async fn read(&self, req: ReadRotationRows) -> Result<Vec<RotationRow>, ServerFnError> {
        self.admit()?;
        let table = self.rows.get(&req.table).cloned().unwrap_or_default();
        Ok(table
            .into_iter()
            .filter(|r| req.after.as_ref().is_none_or(|after| r.id > *after))
            .take(shared::ROTATION_PAGE)
            .collect())
    }
    async fn stage(&self, req: StageRotationRows) -> Result<(), ServerFnError> {
        self.admit()?;
        assert!(req.rows.len() <= shared::ROTATION_PAGE, "the server's cap on a staged batch");
        self.staged.set(self.staged.get() + req.rows.len());
        if req.table == "projects" {
            self.staged_project.replace(req.rows.first().map(|r| r.payload.clone()));
        }
        Ok(())
    }
}

fn run_scan(nginx: &Nginx, k1: &[u8; 32]) -> Result<([u8; 32], Vec<QuarantinedRow>), ServerFnError> {
    run_scan_counting(nginx, k1, |_| {})
}

fn run_scan_counting(nginx: &Nginx, k1: &[u8; 32], sealed: impl FnMut(usize)) -> Result<([u8; 32], Vec<QuarantinedRow>), ServerFnError> {
    scan_once(nginx, k1, None, None, sealed).map(|s| (s.k2, s.quarantine))
}

fn scan_once(nginx: &Nginx, k1: &[u8; 32], hidden: Option<i32>, carry: Option<[u8; 32]>, sealed: impl FnMut(usize)) -> Result<Scanned, ServerFnError> {
    let mut scanning = std::pin::pin!(scan(nginx, Uuid::new_v4(), Uuid::new_v4(), k1, Uuid::new_v4(), hidden, carry, sealed));
    let Poll::Ready(scanned) = scanning.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
        panic!("a request outside the fake");
    };
    scanned
}

fn project_of(rows: usize) -> Vec<(&'static str, usize)> {
    let history = rows / 4;
    let payments = rows / 5;
    vec![("projects", 1), ("users", 12), ("expenses", rows - 13 - payments - history), ("payments", payments), ("project_history", history)]
}

/// Backlog 0.82: a key change scans every row through two calls per page, and nginx answers 429
/// past its burst. However large the project, the scan stays under the limit and stages it all.
#[test]
fn a_key_change_of_ten_thousand_rows_stays_under_nginx_limit() {
    for (case, page_took) in [("an idle page", None), ("the page's own requests took 20 of the burst", Some((20.0, 0)))] {
        let k1 = generate_key();
        let nginx = Nginx::new(&k1, &project_of(10_000), 27);
        nginx.bucket.set(page_took);
        let scanned = run_scan(&nginx, &k1);
        assert_eq!(nginx.refused.get(), 0, "{case}: nginx refused {} of {} requests", nginx.refused.get(), nginx.sent.get());
        let (_, quarantine) = scanned.expect("the key change completes");
        assert!(quarantine.is_empty());
        assert_eq!(nginx.staged.get(), 10_000, "{case}");
    }
}

/// Another request of the page may take the burst the scan counted on: a 429 is waited out and
/// the same page sent again, never an abort.
#[test]
fn a_refused_page_is_waited_out_and_sent_again() {
    let k1 = generate_key();
    let mut nginx = Nginx::new(&k1, &project_of(2_000), 27);
    nginx.refuse = |n| (5..=7).contains(&n);
    let scanned = run_scan(&nginx, &k1);
    assert_eq!(nginx.refused.get(), 3);
    assert!(scanned.is_ok(), "{:?}", scanned.err());
    assert_eq!(nginx.staged.get(), 2_000);
}

/// A limit that never lifts ends the key change after a bounded number of tries per page.
#[test]
fn a_page_refused_every_time_gives_up() {
    let k1 = generate_key();
    let mut nginx = Nginx::new(&k1, &project_of(2_000), 27);
    nginx.refuse = |n| n >= 3;
    let scanned = run_scan(&nginx, &k1);
    assert!(matches!(scanned, Err(ServerFnError::ServerError { code: 429, .. })));
    assert!(nginx.sent.get() <= 3 + 1 + SCAN_RETRIES as usize, "{} requests", nginx.sent.get());
}

/// The time a key change of about 6,000 rows takes paced, at the 27 ms e2e measured and at 50 ms.
#[test]
fn six_thousand_rows_take_seconds_not_minutes() {
    for latency in [27, 50] {
        let k1 = generate_key();
        let nginx = Nginx::new(&k1, &project_of(6_000), latency);
        run_scan(&nginx, &k1).expect("the key change completes");
        assert_eq!(nginx.refused.get(), 0);
        let seconds = nginx.clock.get() as f64 / 1_000.0;
        println!("6,000 rows at {latency} ms a request: {} requests in {seconds:.1} s", nginx.sent.get());
        assert!(seconds < 15.0, "{seconds} s");
    }
}

/// Backlog 0.87: the sheet shows the rows sealed so far, a count that only grows and ends at every
/// row staged; the total is not known before the scan ends.
#[test]
fn the_scan_reports_a_growing_count_of_rows_sealed() {
    let k1 = generate_key();
    let nginx = Nginx::new(&k1, &project_of(2_000), 27);
    let mut counts = Vec::new();
    run_scan_counting(&nginx, &k1, |n| counts.push(n)).expect("the key change completes");
    assert!(counts.len() > 2, "{counts:?}");
    assert!(counts.windows(2).all(|w| w[0] < w[1]), "{counts:?}");
    assert_eq!(counts.last().copied(), Some(nginx.staged.get()));
    assert_eq!(nginx.staged.get(), 2_000);
}

/// Backlog 25.60 (d): every key change, not only a removal, stages the project payload with a new
/// claim-tag secret, which the commit names by its hash and restages every claim under.
#[test]
fn a_key_change_without_a_removal_draws_a_new_claim_tag_secret() {
    use base64::Engine as _;
    for hidden in [None, Some(3)] {
        let (k1, old) = (generate_key(), [0x1cu8; 32]);
        let mut nginx = Nginx::new(&k1, &project_of(300), 27);
        let payload = format!(r#"{{"name":"T","currency":"EUR","claimTagSecret":"{}"}}"#, base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(old));
        nginx.rows.insert("projects".into(), vec![RotationRow { id: "p".into(), payload: encrypt(&k1, &payload).unwrap() }]);

        let scanned = scan_once(&nginx, &k1, hidden, None, |_| {}).expect("the key change completes");

        assert_eq!(scanned.payload_secret, Some(old), "{hidden:?}");
        let new = scanned.new_secret;
        assert_ne!(new, old, "{hidden:?}");
        let staged = nginx.staged_project.borrow().clone().expect("the project row is staged");
        let staged: shared::ProjectPayload = crate::crypto::decrypt_json(&scanned.k2, &staged).unwrap();
        assert_eq!(staged.claim_tag_secret(), Some(new), "{hidden:?}");
    }
}

/// Backlog 25.63: the hash the commit names is that of the secret sealed in the staged project row,
/// one draw for both, so an honest commit never leaves the payload and the stored hash apart.
#[test]
fn the_committed_hash_is_that_of_the_secret_in_the_staged_project_row() {
    let k1 = generate_key();
    let mut nginx = Nginx::new(&k1, &project_of(300), 27);
    nginx.rows.insert("projects".into(), vec![RotationRow { id: "p".into(), payload: encrypt(&k1, r#"{"name":"T","currency":"EUR"}"#).unwrap() }]);
    let scanned = scan_once(&nginx, &k1, None, None, |_| {}).expect("the key change completes");
    let scan = Scan {
        project_id: Uuid::from_u128(9),
        rotation_id: Uuid::nil(),
        key_epoch: 2,
        k2: scanned.k2,
        quarantine: scanned.quarantine,
        members: vec![],
        rows: scanned.rows,
        claim_secrets: ClaimSecrets { old: scanned.payload_secret, new: scanned.new_secret, carried: false },
        hidden: None,
    };

    let (hash, _) = claim_restaging(&scan, &[], &[]);

    let staged = nginx.staged_project.borrow().clone().expect("the project row is staged");
    let staged: shared::ProjectPayload = crate::crypto::decrypt_json(&scan.k2, &staged).unwrap();
    let sealed = staged.claim_tag_secret().expect("a secret in the staged row");
    assert_eq!(hash, Some(Bytes32(shared::claim_tag::claim_secret_hash(&sealed))));
}

/// SPEC 8.5 "No silent wipe" (backlog 25.65 (d)): in the server-fault state a pinned device seals its
/// pin in the new key in place of a new draw, and its commit names no hash and no tag, so the
/// server keeps the stored hash and every tag. Only a pin the stored hash names is carried: another
/// would seal a secret no unpinned device can use under the hash the server keeps (25.63's state).
#[test]
fn in_the_server_fault_state_a_pinned_device_carries_its_pin_into_the_new_key() {
    use base64::Engine as _;
    let (k1, pin, replaced) = (generate_key(), [0x50u8; 32], [0x51u8; 32]);
    let mut nginx = Nginx::new(&k1, &project_of(300), 27);
    let payload = format!(r#"{{"name":"T","currency":"EUR","claimTagSecret":"{}"}}"#, base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(replaced));
    nginx.rows.insert("projects".into(), vec![RotationRow { id: "p".into(), payload: encrypt(&k1, &payload).unwrap() }]);

    let stored_replaced = claims_at_key_change(false, true, Some(pin), Some(replaced), Some(shared::claim_tag::claim_secret_hash(&replaced)));
    assert_eq!(stored_replaced, ClaimsAtKeyChange::Refused, "a pin the stored hash does not name is never carried");
    assert_eq!(claim_secrets(stored_replaced, false, Some(pin), pin), None);
    let claims = claims_at_key_change(false, true, Some(pin), Some(replaced), Some(shared::claim_tag::claim_secret_hash(&pin)));
    assert_eq!(claims, ClaimsAtKeyChange::CarryPin(pin));
    assert_eq!(claims_at_key_change(false, true, Some(pin), Some(replaced), None), ClaimsAtKeyChange::CarryPin(pin), "none stored yet");
    let scanned = scan_once(&nginx, &k1, None, Some(pin), |_| {}).expect("the key change completes");
    let staged = nginx.staged_project.borrow().clone().expect("the project row is staged");
    let staged: shared::ProjectPayload = crate::crypto::decrypt_json(&scanned.k2, &staged).unwrap();
    assert_eq!(staged.claim_tag_secret(), Some(pin), "the pin, not the payload's, not a new draw");

    let carried = claim_secrets(claims, false, Some(pin), scanned.new_secret).expect("a pinned device's key change goes ahead");
    let scan = Scan {
        project_id: Uuid::from_u128(9),
        rotation_id: Uuid::nil(),
        key_epoch: 2,
        k2: scanned.k2,
        quarantine: scanned.quarantine,
        members: vec![],
        rows: scanned.rows,
        claim_secrets: carried,
        hidden: None,
    };
    assert_eq!(claim_restaging(&scan, &[], &[]), (None, vec![]), "no hash named, no tag cleared");
    assert_eq!(claim_secrets(claims, true, Some(pin), pin), None, "no reset of the claims in the fault state");
}
