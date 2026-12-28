use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::error::PosterError;

fn int_like(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_u64().and_then(|u| i64::try_from(u).ok())),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

fn str_like(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn opt_int(obj: &Map<String, Value>, key: &str) -> Result<Option<i64>, PosterError> {
    match obj.get(key) {
        None => Ok(None),
        Some(v) if v.is_null() => Ok(None),
        Some(v) => int_like(v)
            .map(Some)
            .ok_or_else(|| PosterError::InvalidResponse {
                reason: format!("{key} is present but not an integer"),
            }),
    }
}

fn opt_str(obj: &Map<String, Value>, key: &str) -> Option<String> {
    obj.get(key)
        .and_then(|v| if v.is_null() { None } else { str_like(v) })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetFranchiseSpotsParams;

impl GetFranchiseSpotsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, PartialEq)]
pub struct FranchiseSpot {
    pub spot_id: Option<i64>,
    pub name: Option<String>,
    pub address: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for FranchiseSpot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("FranchiseSpot")
            .field("spot_id", &self.spot_id)
            .field("name", &redacted(&self.name))
            .field("address", &redacted(&self.address))
            .field("extra_len", &extra_len)
            .finish()
    }
}

// The probed envelope is a bare array under `response` (empty when there are
// no franchisees); the unobserved docs shape is preserved through `extra`.
pub fn parse_franchise_spot(value: &Value) -> Result<FranchiseSpot, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "franchise spot is not an object".to_string(),
        });
    };
    const KNOWN: &[&str] = &["spot_id", "name", "address"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(FranchiseSpot {
        spot_id: opt_int(obj, "spot_id")?,
        name: opt_str(obj, "name"),
        address: opt_str(obj, "address"),
        extra,
    })
}

#[cfg(test)]
mod tests;
