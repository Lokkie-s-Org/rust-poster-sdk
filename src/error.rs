use thiserror::Error;

#[derive(Debug, Error)]
pub enum PosterError {
    #[error("operation blocked: {reason}")]
    Blocked { reason: String },
    #[error("transport failure: {message}")]
    Transport { message: String },
    #[error("Poster HTTP {status} rejection{}", describe_code(*code, message.as_ref()))]
    Http {
        status: u16,
        code: Option<i64>,
        message: Option<String>,
    },
    #[error("invalid response: {reason}")]
    InvalidResponse { reason: String },
    #[error("outcome unknown for mutation {operation}: the request may have been applied")]
    OutcomeUnknown { operation: &'static str },
}

fn describe_code(code: Option<i64>, message: Option<&String>) -> String {
    let mut parts = Vec::new();
    if let Some(c) = code {
        parts.push(format!(" (code {c})"));
    }
    if let Some(m) = message {
        parts.push(format!(": {m}"));
    }
    parts.concat()
}

impl PosterError {
    pub fn is_outcome_unknown(&self) -> bool {
        matches!(self, PosterError::OutcomeUnknown { .. })
    }
}
