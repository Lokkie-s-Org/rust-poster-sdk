use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use reqwest::{redirect::Policy, Client as HttpClient};
use serde_json::Value;

use crate::config::ClientConfig;
use crate::envelope::parse_envelope;
use crate::error::PosterError;
use crate::request::{MethodKind, RequestSpec};
use crate::route::build_url;

fn start_deadline(config: &ClientConfig) -> Instant {
    let now = Instant::now();
    now.checked_add(config.total_deadline)
        .or_else(|| now.checked_add(config.request_timeout))
        .unwrap_or(now)
}

#[allow(dead_code)] // status retained for classification diagnostics
enum Attempt {
    Ok(Value),
    Retryable {
        error: PosterError,
        retry_after: Option<Duration>,
        status: Option<u16>,
        strict_error: bool,
        truncated: bool,
    },
    Fatal {
        error: PosterError,
        status: Option<u16>,
        strict_error: bool,
        truncated: bool,
    },
}

pub struct Executor {
    http: HttpClient,
    config: ClientConfig,
    origin: String,
    token: String,
}

impl Executor {
    pub fn new(token: String, config: ClientConfig) -> Result<Self, PosterError> {
        config.validate()?;
        let http = HttpClient::builder()
            .timeout(config.request_timeout)
            // Pin the retry policy: reqwest performs no automatic retries
            // for this client. Read retries are driven explicitly by
            // execute_read and mutations are issued exactly once.
            .retry(reqwest::retry::never())
            .redirect(Policy::none())
            .pool_max_idle_per_host(4)
            .build()
            .map_err(|e| PosterError::Transport {
                message: sanitize_reqwest_error(&e),
            })?;
        let origin = config.normalized_origin()?;
        Ok(Self {
            http,
            config,
            origin,
            token,
        })
    }

    pub async fn execute_read(
        &self,
        spec: &RequestSpec,
        operation: &'static str,
    ) -> Result<Value, PosterError> {
        let deadline = start_deadline(&self.config);
        let mut attempt = 0usize;
        loop {
            if Instant::now() >= deadline {
                return Err(PosterError::Transport {
                    message: format!("total deadline exceeded for {operation}"),
                });
            }
            match self.send_once(spec, deadline).await {
                Attempt::Ok(v) => return Ok(v),
                Attempt::Fatal {
                    error, truncated, ..
                } => {
                    if truncated {
                        return Err(PosterError::Transport {
                            message: "response body truncated".to_string(),
                        });
                    }
                    return Err(error);
                }
                Attempt::Retryable {
                    error,
                    retry_after,
                    truncated,
                    ..
                } => {
                    if attempt >= self.config.max_read_retries || Instant::now() >= deadline {
                        if truncated {
                            return Err(PosterError::Transport {
                                message: "response body truncated".to_string(),
                            });
                        }
                        return Err(error);
                    }
                    attempt += 1;
                    let wait = retry_after.unwrap_or(Duration::from_millis(100));
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if wait > remaining {
                        if truncated {
                            return Err(PosterError::Transport {
                                message: "response body truncated".to_string(),
                            });
                        }
                        return Err(error);
                    }
                    tokio::time::sleep(wait).await;
                }
            }
        }
    }

    pub async fn execute_mutation(
        &self,
        spec: &RequestSpec,
        operation: &'static str,
    ) -> Result<Value, PosterError> {
        let deadline = start_deadline(&self.config);
        match self.send_once(spec, deadline).await {
            Attempt::Ok(v) => {
                // Success requires a decodable, non-null ack payload:
                // `response` for most mutations, or `success` where the
                // wire uses that envelope instead. This is only a
                // transport-level gate: domain parsers must still decode
                // the specific ack shape before treating a write as
                // confirmed.
                let ack_present = v.is_object()
                    && (v.get("response").is_some_and(|r| !r.is_null())
                        || v.get("success").is_some_and(|r| !r.is_null()));
                if ack_present {
                    Ok(v)
                } else {
                    Err(PosterError::OutcomeUnknown { operation })
                }
            }
            Attempt::Retryable {
                error,
                strict_error,
                ..
            }
            | Attempt::Fatal {
                error,
                strict_error,
                ..
            } => {
                // Only a strict Poster error envelope on 4xx proves
                // rejection; 3xx/408/5xx, truncated or invalid acks and
                // transport failures are unknown outcomes.
                if strict_error {
                    Err(error)
                } else {
                    Err(PosterError::OutcomeUnknown { operation })
                }
            }
        }
    }

    async fn send_once(&self, spec: &RequestSpec, deadline: Instant) -> Attempt {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Attempt::Fatal {
                error: PosterError::Transport {
                    message: "total deadline exceeded".to_string(),
                },
                status: None,
                strict_error: false,
                truncated: false,
            };
        }
        let url = build_url(&self.origin, &spec.path);
        let mut query: Vec<(String, String)> = spec.query.clone();
        query.push(("format".to_string(), "json".to_string()));
        query.push(("token".to_string(), self.token.clone()));
        let mut builder = match spec.method {
            MethodKind::Get => self.http.get(&url),
            MethodKind::Post => self.http.post(&url),
        }
        .query(&query)
        .timeout(std::cmp::min(self.config.request_timeout, remaining));
        if let Some(body) = &spec.json_body {
            builder = builder.json(body);
        }
        let response = match builder.send().await {
            Ok(r) => r,
            Err(e) => {
                return Attempt::Retryable {
                    error: PosterError::Transport {
                        message: sanitize_reqwest_error(&e),
                    },
                    retry_after: None,
                    status: None,
                    strict_error: false,
                    truncated: false,
                }
            }
        };
        let status = response.status();
        let retry_after = response
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(parse_retry_after);
        let bytes = match response.bytes().await {
            Ok(b) => b,
            Err(e) => {
                // Status and headers are already known: a truncated body
                // must not discard them (e.g. a 429 with Retry-After).
                let code = status.as_u16();
                let _ = e;
                let error = PosterError::Http {
                    status: code,
                    code: None,
                    message: None,
                };
                return if code == 429 || code >= 500 {
                    Attempt::Retryable {
                        error,
                        retry_after,
                        status: Some(code),
                        strict_error: false,
                        truncated: true,
                    }
                } else {
                    Attempt::Fatal {
                        error,
                        status: Some(code),
                        strict_error: false,
                        truncated: true,
                    }
                };
            }
        };
        match parse_envelope(status.as_u16(), &bytes, &self.token) {
            Ok(v) => Attempt::Ok(v),
            Err(error) => {
                let code = status.as_u16();
                let strict_error = is_strict_poster_error(code, &bytes);
                if code == 429 || code >= 500 {
                    Attempt::Retryable {
                        error,
                        retry_after,
                        status: Some(code),
                        strict_error,
                        truncated: false,
                    }
                } else {
                    Attempt::Fatal {
                        error,
                        status: Some(code),
                        strict_error,
                        truncated: false,
                    }
                }
            }
        }
    }
}

// A strict Poster error envelope on 4xx (except 408): flat integer error,
// flat string error, or nested {"error": {"code": int, "message": string}}.
fn is_strict_poster_error(status: u16, bytes: &[u8]) -> bool {
    if !(400..500).contains(&status) || status == 408 {
        return false;
    }
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(bytes) else {
        return false;
    };
    match value.get("error") {
        Some(serde_json::Value::Number(n)) => n.is_i64(),
        Some(serde_json::Value::String(_)) => true,
        Some(serde_json::Value::Object(o)) => {
            o.get("code").and_then(serde_json::Value::as_i64).is_some()
                && o.get("message")
                    .and_then(serde_json::Value::as_str)
                    .is_some()
        }
        _ => false,
    }
}

fn sanitize_reqwest_error(e: &reqwest::Error) -> String {
    if e.is_timeout() {
        "timeout".to_string()
    } else if e.is_connect() {
        "connect failed".to_string()
    } else {
        "request failed".to_string()
    }
}

fn month_number(name: &str) -> Option<i64> {
    Some(match name {
        "Jan" => 1,
        "Feb" => 2,
        "Mar" => 3,
        "Apr" => 4,
        "May" => 5,
        "Jun" => 6,
        "Jul" => 7,
        "Aug" => 8,
        "Sep" => 9,
        "Oct" => 10,
        "Nov" => 11,
        "Dec" => 12,
        _ => return None,
    })
}

fn is_valid_weekday(name: &str) -> bool {
    matches!(
        name,
        "Mon"
            | "Tue"
            | "Wed"
            | "Thu"
            | "Fri"
            | "Sat"
            | "Sun"
            | "Monday"
            | "Tuesday"
            | "Wednesday"
            | "Thursday"
            | "Friday"
            | "Saturday"
            | "Sunday"
    )
}

fn days_in_month(month: i64, year: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 0,
    }
}

fn epoch_from_civil(
    day: i64,
    month: i64,
    year: i64,
    hour: i64,
    minute: i64,
    second: i64,
) -> Option<i64> {
    if !(1..=days_in_month(month, year)).contains(&day)
        || !(0..=23).contains(&hour)
        || !(0..=59).contains(&minute)
        || !(0..=60).contains(&second)
        // A leap second (RFC 9110 section 5.6.7) is only valid at
        // 23:59:60; clamp it to 59 for the epoch computation.
        || (second == 60 && (hour != 23 || minute != 59))
    {
        return None;
    }
    let second = if second == 60 { 59 } else { second };
    let (day, month, year, hour, minute, second) = (
        i128::from(day),
        i128::from(month),
        i128::from(year),
        i128::from(hour),
        i128::from(minute),
        i128::from(second),
    );
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    i64::try_from(days * 86400 + hour * 3600 + minute * 60 + second).ok()
}

// Current UTC civil date-time as (year, month, day, hour, minute, second).
fn current_utc_datetime() -> (i64, i64, i64, i64, i64, i64) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i128)
        .unwrap_or(0);
    let z = secs.div_euclid(86400) + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let day = doy - (153 * mp + 2) / 5 + 1;
    if month <= 2 {
        year += 1;
    }
    let within_day = secs.rem_euclid(86400);
    (
        year as i64,
        month as i64,
        day as i64,
        (within_day / 3600) as i64,
        ((within_day % 3600) / 60) as i64,
        (within_day % 60) as i64,
    )
}

// Pick the year with the given last two digits whose full date-time is
// within 50 years of now: a candidate more than 50 years in the future
// moves back one century, and one whose next century is still within
// 50 years moves forward. Comparing whole date-times (not just years)
// keeps e.g. 31-Dec-76 in 1976 when now is before 31-Dec-2076.
fn resolve_two_digit_year(
    year2: i64,
    day: i64,
    month: i64,
    hour: i64,
    minute: i64,
    second: i64,
) -> i64 {
    resolve_two_digit_year_at(
        year2,
        day,
        month,
        hour,
        minute,
        second,
        current_utc_datetime(),
    )
}

fn resolve_two_digit_year_at(
    year2: i64,
    day: i64,
    month: i64,
    hour: i64,
    minute: i64,
    second: i64,
    (now_year, now_month, now_day, now_hour, now_minute, now_second): (
        i64,
        i64,
        i64,
        i64,
        i64,
        i64,
    ),
) -> i64 {
    let mut year = year2 + 2000;
    let within_50_years = |candidate: i64| -> bool {
        let bound = (
            now_year + 50,
            now_month,
            now_day,
            now_hour,
            now_minute,
            now_second,
        );
        (candidate, month, day, hour, minute, second) <= bound
    };
    while !within_50_years(year) {
        year -= 100;
    }
    while within_50_years(year + 100) {
        year += 100;
    }
    year
}

fn parse_hh_mm_ss(value: &str) -> Option<(i64, i64, i64)> {
    let mut parts = value.split(':');
    let hour: i64 = parts.next()?.parse().ok()?;
    let minute: i64 = parts.next()?.parse().ok()?;
    let second: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((hour, minute, second))
}

// Accept the three HTTP-date formats of RFC 9110 section 5.6.7 with strict
// calendar validation; anything else is rejected.
fn parse_http_date(value: &str) -> Option<i64> {
    let value = value.trim();
    // IMF-fixdate: "Sun, 06 Nov 1994 08:49:37 GMT"
    if let Some((weekday, rest)) = value.split_once(", ") {
        if !is_valid_weekday(weekday) {
            return None;
        }
        if let Some((date_part, zone)) = rest.rsplit_once(' ') {
            if zone != "GMT" {
                return None;
            }
            if date_part.contains('-') {
                // RFC 850: "Sunday, 06-Nov-94 08:49:37 GMT"
                let mut fields = date_part.split(' ');
                let date = fields.next()?;
                let (hour, minute, second) = parse_hh_mm_ss(fields.next()?)?;
                if fields.next().is_some() {
                    return None;
                }
                let mut dmy = date.split('-');
                let day: i64 = dmy.next()?.parse().ok()?;
                let month = month_number(dmy.next()?)?;
                let year2: i64 = dmy.next()?.parse().ok()?;
                if dmy.next().is_some() || !(0..=99).contains(&year2) {
                    return None;
                }
                // RFC 9110 section 5.6.7: a two-digit year more than 50
                // years in the future means the most recent past year with
                // the same last two digits (relative to now).
                let year = resolve_two_digit_year(year2, day, month, hour, minute, second);
                return epoch_from_civil(day, month, year, hour, minute, second);
            }
            // IMF-fixdate: "06 Nov 1994 08:49:37"
            let mut fields = date_part.split(' ');
            let day: i64 = fields.next()?.parse().ok()?;
            let month = month_number(fields.next()?)?;
            let year: i64 = fields.next()?.parse().ok()?;
            let (hour, minute, second) = parse_hh_mm_ss(fields.next()?)?;
            if fields.next().is_some() {
                return None;
            }
            return epoch_from_civil(day, month, year, hour, minute, second);
        }
        return None;
    }
    // asctime: "Sun Nov  6 08:49:37 1994"
    let fields: Vec<&str> = value.split(' ').filter(|f| !f.is_empty()).collect();
    if fields.len() != 5 || !is_valid_weekday(fields[0]) {
        return None;
    }
    let month = month_number(fields[1])?;
    let day: i64 = fields[2].parse().ok()?;
    let (hour, minute, second) = parse_hh_mm_ss(fields[3])?;
    let year: i64 = fields[4].parse().ok()?;
    epoch_from_civil(day, month, year, hour, minute, second)
}

fn parse_retry_after(value: &str) -> Option<Duration> {
    let value = value.trim();
    if let Ok(secs) = value.parse::<u64>() {
        return Some(Duration::from_secs(secs));
    }
    let target = parse_http_date(value)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs() as i64;
    if target <= now {
        Some(Duration::ZERO)
    } else {
        Some(Duration::from_secs((target - now) as u64))
    }
}

#[cfg(test)]
mod tests;
