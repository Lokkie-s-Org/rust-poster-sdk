use std::collections::VecDeque;
use std::time::Duration;

use super::*;
use crate::test_support::{MockServer, Reply};
use crate::CreateEmployeeParams;

fn executor(mock: &MockServer, retries: usize, timeout_ms: u64) -> Executor {
    let config = ClientConfig {
        base_url: mock.base_url.clone(),
        request_timeout: Duration::from_millis(timeout_ms),
        total_deadline: Duration::from_secs(5),
        max_read_retries: retries,
        allow_insecure_loopback: true,
    };
    Executor::new("FAKE-TOKEN".to_string(), config).unwrap()
}

#[tokio::test]
async fn read_retries_on_500_then_succeeds() {
    let mock = MockServer::start(VecDeque::from([
        Reply::json(500, "{\"error\":1,\"message\":\"boom\"}"),
        Reply::json(200, "{\"response\":[]}"),
    ]));
    let ex = executor(&mock, 2, 2000);
    let v = ex
        .execute_read(
            &RequestSpec::get("/api/menu.getCategories".into(), vec![]),
            "menu.getCategories",
        )
        .await
        .unwrap();
    assert!(v.get("response").is_some());
    assert_eq!(mock.recorded().len(), 2);
    assert!(mock.recorded()[0].query.contains("format=json"));
    assert!(mock.recorded()[0].query.contains("token=FAKE-TOKEN"));
    assert_eq!(mock.recorded()[0].path, "/api/menu.getCategories");
    assert_eq!(mock.recorded()[0].method, "GET");
}

#[tokio::test]
async fn read_does_not_retry_client_rejection() {
    let mock = MockServer::start(VecDeque::from([Reply::json(
        200,
        "{\"error\":10,\"message\":\"nope\"}",
    )]));
    let ex = executor(&mock, 2, 2000);
    let e = ex
        .execute_read(
            &RequestSpec::get("/api/menu.getCategories".into(), vec![]),
            "menu.getCategories",
        )
        .await
        .unwrap_err();
    assert!(matches!(e, PosterError::Http { code: Some(10), .. }));
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn mutation_withheld_response_is_outcome_unknown_once() {
    let mut reply = Reply::json(200, "{\"response\":{}}");
    reply.hang_secs = 5;
    let mock = MockServer::start(VecDeque::from([reply]));
    let ex = executor(&mock, 2, 150);
    let e = ex
        .execute_mutation(
            &RequestSpec::post(
                "/api/menu.createCategory".into(),
                serde_json::json!({"category_name":"X"}),
            ),
            "menu.createCategory",
        )
        .await
        .unwrap_err();
    assert!(e.is_outcome_unknown());
    for _ in 0..200 {
        if !mock.recorded().is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(mock.recorded().len(), 1);
    assert_eq!(mock.recorded()[0].method, "POST");
}

#[tokio::test]
async fn http_error_display_redacts_token() {
    let mock = MockServer::start(VecDeque::new());
    let ex = executor(&mock, 0, 200);
    // Server returns canned 500 without a query token leak check: error display must not contain the token.
    let e = ex
        .execute_read(
            &RequestSpec::get("/api/menu.getCategories".into(), vec![]),
            "menu.getCategories",
        )
        .await
        .unwrap_err();
    assert!(!format!("{e:?} {e}").contains("FAKE-TOKEN"), "{e:?}");
}

#[tokio::test]
async fn genuine_transport_failure_redacts_token() {
    // Connection refused: bind then drop a listener to get a closed port.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let config = ClientConfig {
        base_url: format!("http://{addr}"),
        request_timeout: Duration::from_millis(200),
        total_deadline: Duration::from_secs(2),
        max_read_retries: 0,
        allow_insecure_loopback: true,
    };
    let ex = Executor::new("FAKE-TOKEN+x/y".to_string(), config).unwrap();
    let e = ex
        .execute_read(
            &RequestSpec::get("/api/menu.getCategories".into(), vec![]),
            "menu.getCategories",
        )
        .await
        .unwrap_err();
    let shown = format!("{e:?} {e}");
    assert!(!shown.contains("FAKE-TOKEN+x/y"), "{shown}");
    assert!(!shown.contains("FAKE-TOKEN%2Bx%2Fy"), "{shown}");
    assert!(!shown.contains("/api/menu.getCategories"), "{shown}");
}

#[tokio::test]
async fn mutation_invalid_json_ack_is_outcome_unknown_once() {
    let mock = MockServer::start(VecDeque::from([Reply::json(200, "not json")]));
    let ex = executor(&mock, 2, 2000);
    let e = ex
        .execute_mutation(
            &RequestSpec::post(
                "/api/menu.createCategory".into(),
                serde_json::json!({"category_name": "X"}),
            ),
            "menu.createCategory",
        )
        .await
        .unwrap_err();
    assert!(e.is_outcome_unknown());
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn mutation_empty_object_ack_is_outcome_unknown_once() {
    let mock = MockServer::start(VecDeque::from([Reply::json(200, "{}")]));
    let ex = Executor::new(
        "FAKE-TOKEN".to_string(),
        ClientConfig {
            base_url: mock.base_url.clone(),
            request_timeout: Duration::from_secs(2),
            total_deadline: Duration::from_secs(5),
            max_read_retries: 0,
            allow_insecure_loopback: true,
        },
    )
    .unwrap();
    let e = ex
        .execute_mutation(
            &RequestSpec::post(
                "/api/menu.createCategory".into(),
                serde_json::json!({"category_name": "X"}),
            ),
            "menu.createCategory",
        )
        .await
        .unwrap_err();
    assert!(e.is_outcome_unknown());
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn attempt_timeout_is_capped_by_total_deadline() {
    let mut reply = Reply::json(200, "{\"response\":[]}");
    reply.hang_secs = 3;
    let mock = MockServer::start(VecDeque::from([reply]));
    let ex = Executor::new(
        "FAKE-TOKEN".to_string(),
        ClientConfig {
            base_url: mock.base_url.clone(),
            request_timeout: Duration::from_millis(900),
            total_deadline: Duration::from_millis(90),
            max_read_retries: 0,
            allow_insecure_loopback: true,
        },
    )
    .unwrap();
    let started = Instant::now();
    let e = ex
        .execute_read(
            &RequestSpec::get("/api/menu.getCategories".into(), vec![]),
            "menu.getCategories",
        )
        .await
        .unwrap_err();
    assert!(
        started.elapsed() < Duration::from_millis(400),
        "elapsed {:?}",
        started.elapsed()
    );
    assert!(matches!(e, PosterError::Transport { .. }));
    assert!(!format!("{e:?} {e}").contains("/api/"), "{e:?}");
}

fn format_imf_fixdate(unix: i64) -> String {
    let days = unix.div_euclid(86400);
    let secs = unix.rem_euclid(86400);
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }
    let weekdays = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{}, {:02} {} {:04} {:02}:{:02}:{:02} GMT",
        weekdays[((days + 4).rem_euclid(7)) as usize],
        d,
        months[(m - 1) as usize],
        y,
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

#[tokio::test]
async fn retry_after_http_date_is_honoured() {
    let mut first = Reply::json(429, "{\"error\":1,\"message\":\"slow down\"}");
    let target = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
        + 3;
    first
        .headers
        .push(("Retry-After".into(), format_imf_fixdate(target)));
    let mock = MockServer::start(VecDeque::from([
        first,
        Reply::json(200, "{\"response\":[]}"),
    ]));
    let ex = executor(&mock, 1, 2000);
    let started = Instant::now();
    let v = ex
        .execute_read(
            &RequestSpec::get("/api/menu.getCategories".into(), vec![]),
            "menu.getCategories",
        )
        .await
        .unwrap();
    assert!(v.get("response").is_some());
    assert_eq!(mock.recorded().len(), 2);
    assert!(
        started.elapsed() >= Duration::from_millis(1900),
        "elapsed {:?}",
        started.elapsed()
    );
}

#[test]
fn parse_retry_after_forms() {
    assert_eq!(parse_retry_after("0"), Some(Duration::ZERO));
    assert_eq!(parse_retry_after("5"), Some(Duration::from_secs(5)));
    assert_eq!(
        parse_retry_after("Thu, 01 Jan 1970 00:00:00 GMT"),
        Some(Duration::ZERO)
    );
    assert_eq!(parse_retry_after("garbage"), None);
}

#[tokio::test]
async fn mutation_null_response_ack_is_outcome_unknown_once() {
    let mock = MockServer::start(VecDeque::from([Reply::json(200, "{\"response\":null}")]));
    let ex = executor(&mock, 0, 2000);
    let e = ex
        .execute_mutation(
            &RequestSpec::post(
                "/api/menu.createCategory".into(),
                serde_json::json!({"category_name": "X"}),
            ),
            "menu.createCategory",
        )
        .await
        .unwrap_err();
    assert!(e.is_outcome_unknown());
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn attempt_timeout_is_min_of_request_and_deadline() {
    let mut reply = Reply::json(200, "{\"response\":[]}");
    reply.hang_secs = 3;
    let mock = MockServer::start(VecDeque::from([reply]));
    let ex = Executor::new(
        "FAKE-TOKEN".to_string(),
        ClientConfig {
            base_url: mock.base_url.clone(),
            request_timeout: Duration::from_millis(85),
            total_deadline: Duration::from_millis(1800),
            max_read_retries: 0,
            allow_insecure_loopback: true,
        },
    )
    .unwrap();
    let started = Instant::now();
    let e = ex
        .execute_read(
            &RequestSpec::get("/api/menu.getCategories".into(), vec![]),
            "menu.getCategories",
        )
        .await
        .unwrap_err();
    assert!(
        started.elapsed() < Duration::from_millis(500),
        "elapsed {:?}",
        started.elapsed()
    );
    assert!(matches!(e, PosterError::Transport { .. }));
}

#[tokio::test]
async fn truncated_429_preserves_status_and_retry_after() {
    let mut first = Reply::json(429, "{\"error\":1}");
    first.headers.push(("Retry-After".into(), "1".into()));
    first.truncate = true;
    let mock = MockServer::start(VecDeque::from([
        first,
        Reply::json(200, "{\"response\":[]}"),
    ]));
    let ex = executor(&mock, 1, 2000);
    let started = Instant::now();
    let v = ex
        .execute_read(
            &RequestSpec::get("/api/menu.getCategories".into(), vec![]),
            "menu.getCategories",
        )
        .await
        .unwrap();
    assert!(v.get("response").is_some());
    assert_eq!(mock.recorded().len(), 2);
    assert!(
        started.elapsed() >= Duration::from_millis(900),
        "elapsed {:?}",
        started.elapsed()
    );
}

#[tokio::test]
async fn truncated_503_preserves_status() {
    let mut reply = Reply::json(503, "{\"error\":1}");
    reply.truncate = true;
    let mock = MockServer::start(VecDeque::from([reply]));
    let ex = executor(&mock, 0, 2000);
    let e = ex
        .execute_read(
            &RequestSpec::get("/api/menu.getCategories".into(), vec![]),
            "menu.getCategories",
        )
        .await
        .unwrap_err();
    // Cycle 5: truncated reads surface Transport, never Http.
    assert!(matches!(e, PosterError::Transport { .. }), "{e:?}");
}

#[test]
fn oversized_or_invalid_retry_after_is_ignored_not_panic() {
    assert_eq!(parse_retry_after("99999999999999999999"), None);
    assert_eq!(
        parse_retry_after("Sat, 01 Jan 99999999999999999999 00:00:00 GMT"),
        None
    );
    assert_eq!(parse_retry_after("not-a-date"), None);
    assert_eq!(parse_retry_after("-5"), None);
    assert!(parse_retry_after("Sat, 01 Jan 9999999999 00:00:00 GMT")
        .is_some_and(|d| d.as_secs() > 31_536_000));
}

#[tokio::test]
async fn invalid_retry_after_falls_back_to_default_retry() {
    let mut first = Reply::json(429, "{\"error\":1}");
    first.headers.push(("Retry-After".into(), "garbage".into()));
    let mock = MockServer::start(VecDeque::from([
        first,
        Reply::json(200, "{\"response\":[]}"),
    ]));
    let ex = executor(&mock, 1, 2000);
    let started = Instant::now();
    let v = ex
        .execute_read(
            &RequestSpec::get("/api/menu.getCategories".into(), vec![]),
            "menu.getCategories",
        )
        .await
        .unwrap();
    assert!(v.get("response").is_some());
    assert_eq!(mock.recorded().len(), 2);
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "elapsed {:?}",
        started.elapsed()
    );
}

#[test]
fn http_date_formats_are_accepted_and_validated() {
    assert_eq!(
        parse_retry_after("Sun, 06 Nov 1994 08:49:37 GMT"),
        Some(Duration::ZERO)
    );
    assert_eq!(
        parse_retry_after("Sunday, 06-Nov-94 08:49:37 GMT"),
        Some(Duration::ZERO)
    );
    assert_eq!(
        parse_retry_after("Sun Nov  6 08:49:37 1994"),
        Some(Duration::ZERO)
    );
    assert_eq!(
        parse_retry_after("Sun Nov 6 08:49:37 1994"),
        Some(Duration::ZERO)
    );
    assert_eq!(
        parse_retry_after("Sun, 29 Feb 2024 08:49:37 GMT"),
        Some(Duration::ZERO)
    );
    for bad in [
        "nonsense, 31 Feb 2099 14:02:00 NOTGMT",
        "Sun, 31 Feb 1994 08:49:37 GMT",
        "Sun, 29 Feb 2023 08:49:37 GMT",
        "Sun, 06 Nov 1994 25:49:37 GMT",
        "Funday, 06 Nov 1994 08:49:37 GMT",
        "Sun, 06 Nov 1994 08:49:37 PST",
        "Sun, 06 Nov 1994 08:49:60 GMT",
    ] {
        assert_eq!(parse_retry_after(bad), None, "{bad}");
    }
}

#[tokio::test]
async fn duration_max_deadline_does_not_panic() {
    let mock = MockServer::start(VecDeque::from([Reply::json(200, "{\"response\":[]}")]));
    let ex = Executor::new(
        "FAKE-TOKEN".to_string(),
        ClientConfig {
            base_url: mock.base_url.clone(),
            request_timeout: Duration::from_millis(200),
            total_deadline: Duration::MAX,
            max_read_retries: 0,
            allow_insecure_loopback: true,
        },
    )
    .unwrap();
    let v = ex
        .execute_read(
            &RequestSpec::get("/api/menu.getCategories".into(), vec![]),
            "menu.getCategories",
        )
        .await
        .unwrap();
    assert!(v.get("response").is_some());
}

#[tokio::test]
async fn mutation_truncated_200_ack_is_outcome_unknown_once() {
    let mut reply = Reply::json(200, "{\"response\":{}}");
    reply.truncate = true;
    let mock = MockServer::start(VecDeque::from([reply]));
    let ex = executor(&mock, 0, 2000);
    let e = ex
        .execute_mutation(
            &RequestSpec::post(
                "/api/menu.createCategory".into(),
                serde_json::json!({"category_name": "X"}),
            ),
            "menu.createCategory",
        )
        .await
        .unwrap_err();
    assert!(e.is_outcome_unknown(), "{e:?}");
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn mutation_502_gateway_page_is_outcome_unknown_once() {
    let mock = MockServer::start(VecDeque::from([Reply::json(
        502,
        "<html>Bad Gateway</html>",
    )]));
    let ex = executor(&mock, 0, 2000);
    let e = ex
        .execute_mutation(
            &RequestSpec::post(
                "/api/menu.createCategory".into(),
                serde_json::json!({"category_name": "X"}),
            ),
            "menu.createCategory",
        )
        .await
        .unwrap_err();
    assert!(e.is_outcome_unknown(), "{e:?}");
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn mutation_decodable_error_below_500_is_propagated() {
    let mock = MockServer::start(VecDeque::from([Reply::json(
        400,
        "{\"error\":34,\"message\":\"name is required\"}",
    )]));
    let ex = executor(&mock, 0, 2000);
    let e = ex
        .execute_mutation(
            &RequestSpec::post("/api/access.createEmployee".into(), serde_json::json!({})),
            "access.createEmployee",
        )
        .await
        .unwrap_err();
    assert!(
        matches!(
            e,
            PosterError::Http {
                status: 400,
                code: Some(34),
                ..
            }
        ),
        "{e:?}"
    );
    assert_eq!(mock.recorded().len(), 1);
}

#[test]
fn two_digit_year_is_relative_to_now() {
    // RFC 9110 5.6.7: more than 50 years in the future means the most
    // recent past year with the same last two digits.
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let y70 = parse_http_date("Sunday, 01-Jan-70 00:00:00 GMT").unwrap();
    let y69 = parse_http_date("Saturday, 01-Jan-69 00:00:00 GMT").unwrap();
    // 70 maps to the future (2070 in 2026), 69 to just before it - they
    // must be about a year apart, not a century.
    assert!(y70 > now && y70 - y69 < 400 * 86400, "y70={y70} y69={y69}");
    let y26 = parse_http_date("Sunday, 01-Jan-26 00:00:00 GMT").unwrap();
    assert!(y26 <= now, "current year maps to itself");
}

#[tokio::test]
async fn mutation_302_and_408_are_outcome_unknown_once() {
    for status in [302u16, 408] {
        let mock = MockServer::start(VecDeque::from([Reply::json(
            status,
            "{\"error\":1,\"message\":\"redirect\"}",
        )]));
        let ex = executor(&mock, 0, 2000);
        let e = ex
            .execute_mutation(
                &RequestSpec::post(
                    "/api/menu.createCategory".into(),
                    serde_json::json!({"category_name": "X"}),
                ),
                "menu.createCategory",
            )
            .await
            .unwrap_err();
        assert!(e.is_outcome_unknown(), "status {status}: {e:?}");
        assert_eq!(mock.recorded().len(), 1);
    }
}

#[tokio::test]
async fn truncated_read_is_transport_not_http() {
    let mut reply = Reply::json(200, "{\"response\":[]}");
    reply.truncate = true;
    let mock = MockServer::start(VecDeque::from([reply]));
    let ex = executor(&mock, 0, 2000);
    let e = ex
        .execute_read(
            &RequestSpec::get("/api/menu.getCategories".into(), vec![]),
            "menu.getCategories",
        )
        .await
        .unwrap_err();
    assert!(matches!(e, PosterError::Transport { .. }), "{e:?}");
    assert_eq!(mock.recorded().len(), 1);
}

#[test]
fn params_debug_redacts_secrets() {
    let p = CreateEmployeeParams {
        name: "John".into(),
        user_type: 2,
        pos_pass: Some("PIN-1234".into()),
        login: Some("jdoe".into()),
        pass: Some("hunter2".into()),
    };
    let shown = format!("{p:?}");
    assert!(
        !shown.contains("PIN-1234") && !shown.contains("hunter2") && !shown.contains("jdoe"),
        "{shown}"
    );
    assert!(
        shown.contains("John") && shown.contains("user_type: 2"),
        "{shown}"
    );
}

#[tokio::test]
async fn mutation_success_envelope_ack_is_decodable() {
    let mock = MockServer::start(VecDeque::from([Reply::json(
        200,
        "{\"success\":\"removed\"}",
    )]));
    let ex = executor(&mock, 0, 2000);
    let v = ex
        .execute_mutation(
            &RequestSpec::post(
                "/api/menu.removeCategoryIngredients".into(),
                serde_json::json!({"category_id": 2}),
            ),
            "menu.removeCategoryIngredients",
        )
        .await
        .unwrap();
    assert_eq!(
        v.get("success").and_then(serde_json::Value::as_str),
        Some("removed")
    );
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn truncated_429_with_retry_after_beyond_deadline_is_transport() {
    let mut reply = Reply::json(429, "{}");
    reply.truncate = true;
    reply.headers.push(("Retry-After".into(), "3600".into()));
    let mock = MockServer::start(VecDeque::from([reply]));
    let ex = executor(&mock, 2, 2000);
    let e = ex
        .execute_read(
            &RequestSpec::get("/api/menu.getCategories".into(), vec![]),
            "menu.getCategories",
        )
        .await
        .unwrap_err();
    assert!(matches!(e, PosterError::Transport { .. }), "{e:?}");
    assert_eq!(mock.recorded().len(), 1);
}

#[test]
fn leap_second_and_two_digit_year_use_full_date() {
    let leap = parse_http_date("Tue, 31 Dec 2016 23:59:60 GMT").unwrap();
    let clamped = parse_http_date("Tue, 31 Dec 2016 23:59:59 GMT").unwrap();
    assert_eq!(leap, clamped);
    // Pinned clock: 31-Dec-76 resolves to 1976 when now is 2026, and to
    // 2076 once now is past 31-Dec-2076 - regardless of the wall clock.
    let pinned_now = (2026, 12, 25, 12, 0, 0);
    assert_eq!(
        resolve_two_digit_year_at(76, 31, 12, 0, 0, 0, pinned_now),
        1976
    );
    let dec1976 = parse_http_date("Fri, 31 Dec 1976 00:00:00 GMT").unwrap();
    assert_eq!(epoch_from_civil(31, 12, 1976, 0, 0, 0), Some(dec1976));
    assert_eq!(
        resolve_two_digit_year_at(76, 31, 12, 0, 0, 0, (2077, 1, 1, 0, 0, 0)),
        2076
    );
}
