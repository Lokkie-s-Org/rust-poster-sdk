// Diagnostic redaction is structural, not pattern-matching against guessed
// encodings: percent-decode the text, locate the token in the decoded form,
// and replace the whole original span that produced it. URL spans and
// relative request-targets with a query or fragment are collapsed first.

fn hex_value(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

// Decode every %XX sequence (lenient, case-insensitive hex). Returns the
// decoded bytes plus, for each decoded byte, the original byte range that
// produced it.
fn decode_with_map(text: &str) -> (Vec<u8>, Vec<(usize, usize)>) {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut map = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_value(bytes[i + 1]), hex_value(bytes[i + 2])) {
                decoded.push(hi << 4 | lo);
                map.push((i, i + 3));
                i += 3;
            } else {
                decoded.push(bytes[i]);
                map.push((i, i + 1));
                i += 1;
            }
        } else {
            // Form encoding: '+' stands for a space.
            decoded.push(if bytes[i] == b'+' { b' ' } else { bytes[i] });
            map.push((i, i + 1));
            i += 1;
        }
    }
    (decoded, map)
}

fn find_ci_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|w| w.eq_ignore_ascii_case(needle))
}

// Collapse any absolute-URL substring inside a span, trimming surrounding
// punctuation, parens, brackets and quotes. Returns None when the span
// contains no `scheme://` URL, so ordinary words pass through untouched.
fn collapse_url_substrings(span: &str) -> Option<String> {
    let bytes = span.as_bytes();
    let mut search_from = 0;
    while let Some(rel) = span[search_from..].find("://") {
        let sep = search_from + rel;
        // Scheme must start at a token boundary (start or after a
        // delimiter such as '(', '"' or '<') and be a valid scheme.
        let mut start = sep;
        while start > 0
            && (bytes[start - 1].is_ascii_alphanumeric()
                || matches!(bytes[start - 1], b'+' | b'-' | b'.'))
        {
            start -= 1;
        }
        let scheme = &span[start..sep];
        let valid_scheme = !scheme.is_empty()
            && scheme.as_bytes()[0].is_ascii_alphabetic()
            && scheme
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'));
        if !valid_scheme {
            search_from = sep + 3;
            continue;
        }
        // The URL runs to the end of the whitespace-delimited span;
        // surrounding punctuation is not part of it.
        let mut end = span.len();
        while end > sep + 3
            && matches!(
                bytes[end - 1],
                b')' | b']' | b'}' | b'"' | b'\'' | b'>' | b',' | b';' | b'.' | b':' | b'!' | b'?'
            )
        {
            end -= 1;
        }
        if end <= sep + 3 {
            search_from = sep + 3;
            continue;
        }
        let mut out = String::with_capacity(span.len());
        out.push_str(&span[..start]);
        out.push_str("[path]");
        out.push_str(&span[end..]);
        return Some(out);
    }
    None
}

// Sanitize whitespace-delimited spans: decode every span (percent-decoding,
// '+' as space) and mask any span whose decoded form contains the token
// case-insensitively, or which carries a token= parameter in raw or decoded
// form. Every span with a query or fragment is collapsed so no query
// survives, regardless of scheme or leading slash.
fn sanitize_spans(text: &str, token: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let (span, tail) = rest.split_at(end);
        if !span.is_empty() {
            let decoded = String::from_utf8_lossy(&decode_with_map(span).0).into_owned();
            let has_query = span.contains('?') || span.contains('#');
            // Absolute URLs carry a host (and possibly a path) even
            // without a query or fragment; collapse them like any
            // other URL span.
            let is_absolute_url = span.split_once("://").is_some_and(|(scheme, _)| {
                !scheme.is_empty()
                    && scheme
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
            });
            let leaks_token = !token.is_empty()
                && (find_ci_bytes(span.as_bytes(), token.as_bytes()).is_some()
                    || find_ci_bytes(decoded.as_bytes(), token.as_bytes()).is_some()
                    || find_ci_bytes(span.as_bytes(), b"token=").is_some()
                    || find_ci_bytes(decoded.as_bytes(), b"token=").is_some());
            if leaks_token {
                out.push_str("***");
            } else if let Some(collapsed) = collapse_url_substrings(span) {
                out.push_str(&collapsed);
            } else if has_query || is_absolute_url {
                out.push_str("[path]");
            } else {
                out.push_str(span);
            }
        }
        if tail.is_empty() {
            break;
        }
        let ws_end = tail
            .find(|c: char| !c.is_whitespace())
            .unwrap_or(tail.len());
        out.push_str(&tail[..ws_end]);
        rest = &tail[ws_end..];
    }
    out
}

pub fn redact_token_in_text(text: &str, token: &str) -> String {
    sanitize_spans(text, token)
}

#[cfg(test)]
mod tests;
