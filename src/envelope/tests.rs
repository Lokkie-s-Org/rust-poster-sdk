use super::*;
use crate::error::PosterError;

fn http(e: &PosterError) -> (u16, Option<i64>, Option<String>) {
    match e {
        PosterError::Http {
            status,
            code,
            message,
        } => (*status, *code, message.clone()),
        other => panic!("expected Http, got {other:?}"),
    }
}

#[test]
fn flat_int_error_on_200() {
    let e = parse_envelope(200, br#"{"error":10,"message":"bad"}"#, "TOK").unwrap_err();
    assert_eq!(http(&e), (200, Some(10), Some("bad".into())));
}

#[test]
fn flat_string_error_on_200() {
    let e = parse_envelope(200, br#"{"error":"Method Not Allowed."}"#, "TOK").unwrap_err();
    assert_eq!(http(&e), (200, None, Some("Method Not Allowed.".into())));
}

#[test]
fn nested_error_codes() {
    for code in [10, 11, 20] {
        let body = format!(r#"{{"error":{{"code":{code},"message":"m{}" }}}}"#, code);
        let e = parse_envelope(200, body.as_bytes(), "TOK").unwrap_err();
        assert_eq!(http(&e).1, Some(code));
    }
}

#[test]
fn not_found_and_method_not_allowed_shapes() {
    let e = parse_envelope(
        404,
        br#"{"name":"not_found","message":"no such route"}"#,
        "TOK",
    )
    .unwrap_err();
    assert_eq!(http(&e).0, 404);
    let e = parse_envelope(405, br#"{"error":"Method Not Allowed."}"#, "TOK").unwrap_err();
    assert_eq!(http(&e), (405, None, Some("Method Not Allowed.".into())));
}

#[test]
fn malformed_error_envelopes_do_not_fall_through() {
    for body in [
        br#"{"error":true}"#.as_slice(),
        br#"{"error":{"other":1}}".as_slice(), br#"{"error":[1]}"#.as_slice(),
    ] {
        assert!(
            matches!(
                parse_envelope(200, body, "TOK"),
                Err(PosterError::InvalidResponse { .. })
            ),
            "{body:?}"
        );
    }
}

#[test]
fn non_2xx_malformed_envelope_keeps_status() {
    let bodies: [&[u8]; 3] = [
        br#"{"error":[1],"response":[]}"#,
        br#"{"error":true}"#,
        br#"{"error":{"other":1}}"#,
    ];
    for body in bodies {
        let e = parse_envelope(503, body, "TOK").unwrap_err();
        assert_eq!(http(&e).0, 503, "{body:?}");
    }
}

#[test]
fn encoded_token_in_provider_message_is_redacted() {
    let e = parse_envelope(
        200,
        br#"{"error":10,"message":"bad %46%41%4B%45-%54%4F%4B%45%4E"}"#,
        "FAKE-TOKEN",
    )
    .unwrap_err();
    assert!(!format!("{e:?} {e}").contains("%46"));
    assert!(format!("{e}").contains("***"));
}

#[test]
fn error_null_array_bool_are_invalid_response() {
    for body in [
        "{\"error\":null,\"response\":[]}",
        "{\"error\":[],\"response\":[]}",
        "{\"error\":true,\"response\":[]}",
    ] {
        assert!(
            parse_envelope(200, body.as_bytes(), "FAKE-TOKEN").is_err(),
            "{body}"
        );
    }
    assert!(parse_envelope(200, b"{\"response\":[]}", "FAKE-TOKEN").is_ok());
}
