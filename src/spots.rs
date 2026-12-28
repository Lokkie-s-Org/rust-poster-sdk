use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::error::PosterError;
use crate::storage::{is_json_number_literal, RawNumber};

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

fn opt_value(obj: &Map<String, Value>, key: &str) -> Option<Value> {
    match obj.get(key) {
        None => None,
        Some(v) if v.is_null() => None,
        Some(v) => Some(v.clone()),
    }
}

fn parse_raw_number(v: &Value, key: &str) -> Result<RawNumber, PosterError> {
    if let Some(n) = int_like(v) {
        return Ok(RawNumber::Integer(n));
    }
    match v {
        Value::Number(_) => Ok(RawNumber::Raw(v.clone())),
        Value::String(s) if is_json_number_literal(s.trim()) => Ok(RawNumber::Raw(v.clone())),
        _ => Err(PosterError::InvalidResponse {
            reason: format!("{key} is present but not a number"),
        }),
    }
}

fn opt_raw_number(obj: &Map<String, Value>, key: &str) -> Result<Option<RawNumber>, PosterError> {
    match obj.get(key) {
        None => Ok(None),
        Some(v) if v.is_null() => Ok(None),
        Some(v) => parse_raw_number(v, key).map(Some),
    }
}

fn collect_extra(obj: &Map<String, Value>, known: &[&str]) -> BTreeMap<String, Value> {
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !known.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    extra
}

fn invalid(reason: &str) -> PosterError {
    PosterError::InvalidResponse {
        reason: reason.to_string(),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetSpotsParams;

impl GetSpotsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetSpotParams {
    pub spot_id: i64,
}

impl GetSpotParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        vec![("spot_id".to_string(), self.spot_id.to_string())]
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetSpotTablesHallsParams;

impl GetSpotTablesHallsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetTableHallTablesParams {
    pub spot_id: Option<i64>,
    pub hall_id: Option<String>,
    pub without_deleted: Option<i64>,
}

impl GetTableHallTablesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(spot_id) = self.spot_id {
            pairs.push(("spot_id".to_string(), spot_id.to_string()));
        }
        if let Some(hall_id) = &self.hall_id {
            pairs.push(("hall_id".to_string(), hall_id.clone()));
        }
        if let Some(without_deleted) = self.without_deleted {
            pairs.push(("without_deleted".to_string(), without_deleted.to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct Spot {
    pub spot_id: i64,
    pub name: Option<String>,
    pub address: Option<String>,
    pub region_id: Option<i64>,
    pub lat: Option<Value>,
    pub lng: Option<Value>,
    pub spot_delete: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for Spot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("Spot")
            .field("spot_id", &self.spot_id)
            .field("name", &redacted(&self.name))
            .field("address", &redacted(&self.address))
            .field("region_id", &self.region_id)
            .field("lat", &self.lat)
            .field("lng", &self.lng)
            .field("spot_delete", &self.spot_delete)
            .field("extra_len", &extra_len)
            .finish()
    }
}

const SPOT_KNOWN: &[&str] = &[
    "spot_id",
    "name",
    "address",
    "region_id",
    "lat",
    "lng",
    "spot_delete",
];

pub fn parse_spot(value: &Value) -> Result<Spot, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("spot is not an object"));
    };
    let Some(spot_id) = obj.get("spot_id").and_then(int_like) else {
        return Err(invalid("spot missing numeric spot_id"));
    };
    Ok(Spot {
        spot_id,
        name: opt_str(obj, "name"),
        address: opt_str(obj, "address"),
        region_id: opt_int(obj, "region_id")?,
        lat: opt_value(obj, "lat"),
        lng: opt_value(obj, "lng"),
        spot_delete: opt_int(obj, "spot_delete")?,
        extra: collect_extra(obj, SPOT_KNOWN),
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpotHall {
    pub hall_id: Option<i64>,
    pub hall_name: Option<String>,
    pub hall_order: Option<i64>,
    pub spot_id: Option<i64>,
    pub deleted: Option<i64>,
    pub last_modified_time: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_spot_hall(value: &Value) -> Result<SpotHall, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("spot hall is not an object"));
    };
    const KNOWN: &[&str] = &[
        "hall_id",
        "hall_name",
        "hall_order",
        "spot_id",
        "delete",
        "last_modified_time",
    ];
    Ok(SpotHall {
        hall_id: opt_int(obj, "hall_id")?,
        hall_name: opt_str(obj, "hall_name"),
        hall_order: opt_int(obj, "hall_order")?,
        spot_id: opt_int(obj, "spot_id")?,
        deleted: opt_int(obj, "delete")?,
        last_modified_time: opt_str(obj, "last_modified_time"),
        extra: collect_extra(obj, KNOWN),
    })
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpotTable {
    pub table_id: Option<i64>,
    pub table_num: Option<String>,
    pub table_title: Option<String>,
    pub spot_id: Option<i64>,
    pub table_shape: Option<String>,
    pub hall_id: Option<i64>,
    pub table_x: Option<RawNumber>,
    pub table_y: Option<RawNumber>,
    pub table_height: Option<RawNumber>,
    pub table_width: Option<RawNumber>,
    pub is_deleted: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_spot_table(value: &Value) -> Result<SpotTable, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("spot table is not an object"));
    };
    const KNOWN: &[&str] = &[
        "table_id",
        "table_num",
        "table_title",
        "spot_id",
        "table_shape",
        "hall_id",
        "table_x",
        "table_y",
        "table_height",
        "table_width",
        "is_deleted",
    ];
    Ok(SpotTable {
        table_id: opt_int(obj, "table_id")?,
        table_num: opt_str(obj, "table_num"),
        table_title: opt_str(obj, "table_title"),
        spot_id: opt_int(obj, "spot_id")?,
        table_shape: opt_str(obj, "table_shape"),
        hall_id: opt_int(obj, "hall_id")?,
        table_x: opt_raw_number(obj, "table_x")?,
        table_y: opt_raw_number(obj, "table_y")?,
        table_height: opt_raw_number(obj, "table_height")?,
        table_width: opt_raw_number(obj, "table_width")?,
        is_deleted: opt_int(obj, "is_deleted")?,
        extra: collect_extra(obj, KNOWN),
    })
}

#[cfg(test)]
mod tests;
