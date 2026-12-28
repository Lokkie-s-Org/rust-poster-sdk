pub fn legacy_path(domain: &str, method: &str) -> String {
    format!("/api/{domain}.{method}")
}

pub fn rest_v2_path(suffix: &str) -> String {
    format!("/api/v2/{}", suffix.trim_start_matches('/'))
}

pub fn orders_path() -> &'static str {
    "/api/orders"
}

pub fn storage_path(suffix: &str) -> String {
    format!("/api/storage/{}", suffix.trim_start_matches('/'))
}

pub fn slash_path(suffix: &str) -> String {
    format!("/api/{}", suffix.trim_start_matches('/'))
}

pub fn build_url(base_url: &str, path: &str) -> String {
    format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}

#[cfg(test)]
mod tests;
