use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::error::PosterError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetEntityExtrasParams {
    pub entity_type: String,
    pub entity_id: Option<i64>,
    // Extras values are carried verbatim as JSON values: numbers stay
    // numbers (integer minor units where the wire uses them) and no
    // float coercion is applied.
    pub extras: BTreeMap<String, Value>,
}

impl SetEntityExtrasParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "entity_type".to_string(),
            Value::String(self.entity_type.clone()),
        );
        if let Some(entity_id) = self.entity_id {
            map.insert("entity_id".to_string(), Value::from(entity_id));
        }
        map.insert(
            "extras".to_string(),
            Value::Object(extras_map(&self.extras)),
        );
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteEntityExtrasParams {
    pub entity_type: String,
    pub entity_id: Option<i64>,
    pub extras: Option<BTreeMap<String, Value>>,
}

impl DeleteEntityExtrasParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "entity_type".to_string(),
            Value::String(self.entity_type.clone()),
        );
        if let Some(entity_id) = self.entity_id {
            map.insert("entity_id".to_string(), Value::from(entity_id));
        }
        if let Some(extras) = &self.extras {
            map.insert("extras".to_string(), Value::Object(extras_map(extras)));
        }
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetInfoParams;

impl GetInfoParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeTariffParams {
    pub tariff_key: Option<String>,
}

impl ChangeTariffParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        if let Some(tariff_key) = &self.tariff_key {
            map.insert("tariff_key".to_string(), Value::String(tariff_key.clone()));
        }
        Value::Object(map)
    }
}

fn extras_map(extras: &BTreeMap<String, Value>) -> Map<String, Value> {
    extras.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}

// Success is the bare boolean acknowledgement {"response": true}. Any
// other 2xx shape is an undecodable ack, not a known rejection.
pub fn parse_entity_extras_ack(
    envelope: &Value,
    operation: &'static str,
) -> Result<bool, PosterError> {
    envelope
        .get("response")
        .and_then(Value::as_bool)
        .ok_or(PosterError::OutcomeUnknown { operation })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApplicationInfo {
    pub user: Option<Value>,
    pub owner_info: Option<Value>,
    pub tariff: Option<Value>,
    pub extra: BTreeMap<String, Value>,
}

// Sections are preserved as raw JSON values (strings and numbers alike)
// so the docs-only shape is never coerced before it is observed live.
pub fn parse_application_info(response: &Value) -> Result<ApplicationInfo, PosterError> {
    let Some(obj) = response.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "application.getInfo response is not an object".to_string(),
        });
    };
    const KNOWN: &[&str] = &["user", "ownerInfo", "tariff"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(ApplicationInfo {
        user: obj.get("user").cloned(),
        owner_info: obj.get("ownerInfo").cloned(),
        tariff: obj.get("tariff").cloned(),
        extra,
    })
}

#[cfg(test)]
mod tests;
