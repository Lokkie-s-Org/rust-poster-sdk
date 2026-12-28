use serde_json::Value;

use crate::error::PosterError;
use crate::redact::redact_token_in_text;

pub fn parse_envelope(status: u16, body: &[u8], token: &str) -> Result<Value, PosterError> {
    if body.is_empty() {
        return if (200..300).contains(&status) {
            Err(PosterError::InvalidResponse {
                reason: "empty response body".to_string(),
            })
        } else {
            Err(PosterError::Http {
                status,
                code: None,
                message: None,
            })
        };
    }
    let value: Value = match serde_json::from_slice(body) {
        Ok(v) => v,
        Err(_) => {
            return if (200..300).contains(&status) {
                Err(PosterError::InvalidResponse {
                    reason: "response body is not valid JSON".to_string(),
                })
            } else {
                Err(PosterError::Http {
                    status,
                    code: None,
                    message: None,
                })
            };
        }
    };
    let Some(obj) = value.as_object() else {
        return if (200..300).contains(&status) {
            Err(PosterError::InvalidResponse {
                reason: "response JSON is not an object".to_string(),
            })
        } else {
            Err(PosterError::Http {
                status,
                code: None,
                message: None,
            })
        };
    };
    if let Some(error) = obj.get("error") {
        // Success requires error ABSENT; null/array/bool are unsupported.
        if matches!(
            error,
            Value::Number(_) | Value::String(_) | Value::Object(_)
        ) {
            let parsed = parse_error_value(status, error, obj.get("message"), token);
            // A non-2xx status is a known rejection even when the error body
            // is malformed: keep the status for classification and retries.
            return Err(
                if matches!(parsed, PosterError::InvalidResponse { .. })
                    && !(200..300).contains(&status)
                {
                    PosterError::Http {
                        status,
                        code: None,
                        message: None,
                    }
                } else {
                    parsed
                },
            );
        } else {
            let parsed = PosterError::InvalidResponse {
                reason: "unsupported error shape".to_string(),
            };
            return Err(if !(200..300).contains(&status) {
                PosterError::Http {
                    status,
                    code: None,
                    message: None,
                }
            } else {
                parsed
            });
        }
    }
    if (200..300).contains(&status) {
        Ok(value)
    } else {
        let message = obj
            .get("name")
            .and_then(Value::as_str)
            .or_else(|| obj.get("message").and_then(Value::as_str))
            .map(|m| redact_token_in_text(m, token));
        Err(PosterError::Http {
            status,
            code: None,
            message,
        })
    }
}

fn parse_error_value(
    status: u16,
    error: &Value,
    top_message: Option<&Value>,
    token: &str,
) -> PosterError {
    match error {
        Value::Number(n) => PosterError::Http {
            status,
            code: n.as_i64(),
            message: top_message
                .and_then(Value::as_str)
                .map(|m| redact_token_in_text(m, token)),
        },
        Value::String(s) => PosterError::Http {
            status,
            code: None,
            message: Some(redact_token_in_text(s, token)),
        },
        Value::Object(nested) => {
            let code = nested.get("code").and_then(|c| match c {
                Value::Number(n) => n.as_i64(),
                Value::String(s) => s.parse::<i64>().ok(),
                _ => None,
            });
            let message = nested
                .get("message")
                .and_then(Value::as_str)
                .map(|m| redact_token_in_text(m, token));
            if code.is_none() && message.is_none() {
                return PosterError::InvalidResponse {
                    reason: "malformed error envelope: nested error without code or message"
                        .to_string(),
                };
            }
            PosterError::Http {
                status,
                code,
                message,
            }
        }
        _ => PosterError::InvalidResponse {
            reason: "malformed error envelope: unexpected error value".to_string(),
        },
    }
}

#[cfg(test)]
mod tests;
