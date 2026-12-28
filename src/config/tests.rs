use super::*;
use std::time::Duration;

fn cfg(base: &str, loopback: bool) -> ClientConfig {
    ClientConfig {
        base_url: base.into(),
        request_timeout: Duration::from_secs(1),
        total_deadline: Duration::from_secs(2),
        max_read_retries: 0,
        allow_insecure_loopback: loopback,
    }
}

#[test]
fn fixed_origin_and_default_are_accepted() {
    assert!(cfg("https://joinposter.com", false).validate().is_ok());
    assert!(cfg("https://joinposter.com/", false).validate().is_ok());
    assert!(ClientConfig::default().validate().is_ok());
}

#[test]
fn foreign_https_origin_is_rejected() {
    for base in [
        "https://example.invalid",
        "https://joinposter.com.evil.example",
        "https://joinposter.com:8443",
        "https://joinposter.com/api",
    ] {
        assert!(cfg(base, true).validate().is_err(), "{base}");
    }
}

#[test]
fn non_loopback_http_is_rejected_even_with_opt_in() {
    assert!(cfg("http://example.invalid", true).validate().is_err());
    assert!(cfg("http://192.0.2.1:8080", true).validate().is_err());
    assert!(cfg("http://127.0.0.1:9", true).validate().is_ok());
    assert!(cfg("http://localhost:9", true).validate().is_ok());
    assert!(cfg("http://127.0.0.1:9", false).validate().is_err());
}

#[test]
fn userinfo_bypass_attempts_are_rejected() {
    // The authority is parsed as non-loopback by the HTTP layer even though
    // its user-info begins with a loopback name.
    for base in [
        "http://localhost@evil.example:9",
        "http://127.0.0.1@evil.example:9",
        "http://localhost:9@evil.example",
        "https://joinposter.com@evil.example",
        "http://user:pass@127.0.0.1:9",
    ] {
        assert!(cfg(base, true).validate().is_err(), "{base}");
    }
    assert!(cfg("http://127.0.0.1:9", true).validate().is_ok());
    assert!(cfg("http://[::1]:9", true).validate().is_ok());
}

#[test]
fn base_url_with_path_query_or_fragment_is_rejected() {
    for base in [
        "http://127.0.0.1#local-note",
        "http://127.0.0.1?x=y",
        "http://127.0.0.1/api",
        "https://joinposter.com/api",
        "https://joinposter.com/?x=y",
    ] {
        assert!(cfg(base, true).validate().is_err(), "{base}");
    }
    assert!(cfg("http://127.0.0.1:9", true).validate().is_ok());
}

#[test]
fn whitespace_and_control_in_base_url_rejected() {
    for base in [
        "http://127.0.0.1/ ",
        "http://127.0.0.1/\n",
        "https://joinposter.com\t",
    ] {
        assert!(cfg(base, true).validate().is_err(), "{base:?}");
    }
    assert_eq!(
        cfg("https://joinposter.com/", false)
            .normalized_origin()
            .unwrap(),
        "https://joinposter.com"
    );
    assert_eq!(
        cfg("http://127.0.0.1:9", true).normalized_origin().unwrap(),
        "http://127.0.0.1:9"
    );
}
