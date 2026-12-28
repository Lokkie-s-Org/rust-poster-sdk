use std::time::Duration;

use crate::error::PosterError;

#[derive(Clone, Debug)]
pub struct ClientConfig {
    pub base_url: String,
    pub request_timeout: Duration,
    pub total_deadline: Duration,
    pub max_read_retries: usize,
    pub allow_insecure_loopback: bool,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            base_url: "https://joinposter.com".to_string(),
            request_timeout: Duration::from_secs(10),
            total_deadline: Duration::from_secs(30),
            max_read_retries: 2,
            allow_insecure_loopback: false,
        }
    }
}

impl ClientConfig {
    pub fn validate(&self) -> Result<(), PosterError> {
        let blocked = || {
            PosterError::Blocked {
            reason: "base_url must be exactly https://joinposter.com (plain HTTP is allowed only for loopback mock servers)".to_string(),
        }
        };
        if self
            .base_url
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
        {
            return Err(blocked());
        }
        let parsed = url::Url::parse(&self.base_url).map_err(|_| blocked())?;
        if !parsed.username().is_empty() || parsed.password().is_some() {
            return Err(blocked());
        }
        // Routes are built from the origin only; a path, query or fragment
        // in the base URL would corrupt routing.
        if !(parsed.path().is_empty() || parsed.path() == "/")
            || parsed.query().is_some()
            || parsed.fragment().is_some()
        {
            return Err(blocked());
        }
        if parsed.scheme() == "https" {
            let ok = parsed.host_str() == Some("joinposter.com")
                && parsed.port().is_none()
                && (parsed.path().is_empty() || parsed.path() == "/")
                && parsed.query().is_none();
            return if ok { Ok(()) } else { Err(blocked()) };
        }
        if parsed.scheme() == "http" && self.allow_insecure_loopback {
            let loopback = match parsed.host() {
                Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
                Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
                Some(url::Host::Domain(d)) => d.eq_ignore_ascii_case("localhost"),
                None => false,
            };
            return if loopback { Ok(()) } else { Err(blocked()) };
        }
        Err(blocked())
    }
}

#[cfg(test)]
mod tests;

impl ClientConfig {
    // Canonical origin from the parsed URL; all routes are built from this,
    // never from the raw base string.
    pub fn normalized_origin(&self) -> Result<String, PosterError> {
        self.validate()?;
        let parsed = url::Url::parse(&self.base_url).map_err(|_| PosterError::Blocked {
            reason: "invalid base_url".to_string(),
        })?;
        let host = parsed.host_str().ok_or(PosterError::Blocked {
            reason: "base_url has no host".to_string(),
        })?;
        let mut origin = format!("{}://{}", parsed.scheme(), host);
        if let Some(port) = parsed.port() {
            origin.push(':');
            origin.push_str(&port.to_string());
        }
        Ok(origin)
    }
}
