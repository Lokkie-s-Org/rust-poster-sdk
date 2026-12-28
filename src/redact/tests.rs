use super::*;

#[test]
fn percent_encoded_token_is_masked() {
    // "FAKE-TOKEN" byte-wise percent-encoded (uppercase and lowercase hex).
    let text = "echo token=%46%41%4B%45-%54%4F%4B%45%4E and %46%41%4b%45-%54%4f%4b%45%4e";
    let out = redact_token_in_text(text, "FAKE-TOKEN");
    assert!(!out.contains("%46"), "{out}");
    assert_eq!(out.matches("***").count(), 2);
}

#[test]
fn encoded_token_with_reserved_chars_is_masked() {
    // Token "a b/c+d" as serde_urlencoded would emit it: a+b%2Fc%2Bd.
    let out = redact_token_in_text("bad a+b%2Fc%2Bd here", "a b/c+d");
    assert!(!out.contains("a+b%2Fc%2Bd"), "{out}");
    assert!(out.contains("***"));
}

#[test]
fn tilde_encoded_token_is_masked() {
    let out = redact_token_in_text("echo token=a%7Eb and a%7eb and a~b", "a~b");
    assert!(!out.contains("%7E") && !out.contains("%7e"), "{out}");
    assert_eq!(out.matches("***").count(), 3);
}

#[test]
fn raw_url_and_query_never_survive() {
    let out = redact_token_in_text(
        "bad https://joinposter.com/api/menu.getCategories?token=SECRET&format=json end",
        "SECRET",
    );
    assert!(!out.contains("/api/"), "{out}");
    assert!(!out.contains("token="), "{out}");
    assert!(!out.contains("https://"), "{out}");
}

#[test]
fn partial_percent_encoding_is_masked() {
    let out = redact_token_in_text("echo %41UDIT%7eA%42 end", "AUDIT~AB");
    assert!(
        !out.contains("UDIT") && !out.contains("%41") && !out.contains("%7e"),
        "{out}"
    );
    assert!(out.contains("***"), "{out}");
}

#[test]
fn uppercase_scheme_and_relative_query_are_stripped() {
    let out = redact_token_in_text(
        "see HTTPS://joinposter.com/api/x?token=SECRET&format=json done",
        "SECRET",
    );
    assert!(!out.contains("/api/") && !out.contains("token="), "{out}");
    let out = redact_token_in_text(
        "target /api/menu.getCategories?token=SECRET HTTP/1.1",
        "SECRET",
    );
    assert!(!out.contains("token=") && !out.contains("/api/"), "{out}");
    // Plain path without query is preserved.
    let out = redact_token_in_text("path /api/menu.getCategories only", "SECRET");
    assert!(out.contains("/api/menu.getCategories"), "{out}");
}

#[test]
fn http_url_after_https_url_is_also_stripped() {
    let out = redact_token_in_text(
        "first https://a.example/api/x?token=SECRET then http://b.example/api/y?token=SECRET end",
        "SECRET",
    );
    assert!(!out.contains("/api/") && !out.contains("token="), "{out}");
    assert_eq!(out.matches("***").count(), 2);
}

#[test]
fn sixty_five_mixed_encoding_copies_all_masked() {
    let forms = [
        "AUDIT~AB",
        "%41UDIT%7eA%42",
        "%61udit%7Eab",
        "AUDIT%7EAB",
        "%41%55%44%49%54%7E%41%42",
        "audit%7eab",
        "%41udit~AB",
    ];
    let text = (0..65)
        .map(|i| {
            format!(
                "echo{} {}",
                if i % 3 == 0 { " token=" } else { " " },
                forms[i % forms.len()]
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    let out = redact_token_in_text(&text, "AUDIT~AB");
    assert!(!out.contains("UDIT"), "{out}");
    assert!(!out.to_ascii_lowercase().contains("audit"), "{out}");
    assert!(
        !out.contains("%41") && !out.contains("%7E") && !out.contains("%7e"),
        "{out}"
    );
}

#[test]
fn bare_query_and_relative_target_without_slash_are_masked() {
    let out = redact_token_in_text("err token=SECRET&format=json here", "SECRET");
    assert!(!out.contains("token=") && !out.contains("SECRET"), "{out}");
    let out = redact_token_in_text(
        "target api/menu.getCategories?token=SECRET HTTP/1.1",
        "SECRET",
    );
    assert!(
        !out.contains("token=") && !out.contains("/api/") && !out.contains("SECRET"),
        "{out}"
    );
}

#[test]
fn raw_token_with_plus_or_percent_survives_neither_format() {
    for token in ["A+B/C~D", "A%41B", "SYN+TOK"] {
        let body = format!("{{\"message\":\"provider echoed {token} verbatim\"}}");
        let err = crate::envelope::parse_envelope(502, body.as_bytes(), token).unwrap_err();
        assert!(
            !format!("{err:?}").contains(token),
            "Debug leaked {token}: {err:?}"
        );
        assert!(
            !format!("{err}").contains(token),
            "Display leaked {token}: {err}"
        );
        assert!(format!("{err:?}").contains("***"), "{err:?}");
    }
}

#[test]
fn absolute_url_without_query_is_collapsed() {
    let out = redact_token_in_text(
        "see https://joinposter.example/api/menu.getCategories and http://internal.example/private/path end",
        "SECRET",
    );
    assert_eq!(out, "see [path] and [path] end", "{out}");
}

#[test]
fn parenthesized_url_without_query_is_collapsed() {
    let out = redact_token_in_text("see (https://example.com/path) now", "SECRET");
    assert_eq!(out, "see ([path]) now");
}

#[test]
fn quoted_url_is_collapsed_keeping_quotes() {
    let out = redact_token_in_text(
        "\"https://example.com/path\" and 'https://example.com'",
        "SECRET",
    );
    assert_eq!(out, "\"[path]\" and '[path]'");
}

#[test]
fn plain_url_without_query_is_collapsed() {
    let out = redact_token_in_text("open https://example.com/path end", "SECRET");
    assert_eq!(out, "open [path] end");
}

#[test]
fn bracketed_and_trailing_punct_url_is_collapsed() {
    let out = redact_token_in_text("[https://example.com/a], next.", "SECRET");
    assert_eq!(out, "[[path]], next.");
}

#[test]
fn non_url_words_are_unaffected() {
    let out = redact_token_in_text("plain words example.com and file.txt stay", "SECRET");
    assert_eq!(out, "plain words example.com and file.txt stay");
}
