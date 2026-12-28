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

fn opt_value(obj: &Map<String, Value>, key: &str) -> Option<Value> {
    match obj.get(key) {
        None => None,
        Some(v) if v.is_null() => None,
        Some(v) => Some(v.clone()),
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
pub struct GetEmployeesParams;

impl GetEmployeesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetTabletsParams;

impl GetTabletsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetAccessSpotsParams {
    // Wire name is '1c'; emitted only when true.
    pub one_c: Option<bool>,
}

impl GetAccessSpotsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if self.one_c == Some(true) {
            pairs.push(("1c".to_string(), "true".to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct Employee {
    pub user_id: i64,
    pub name: Option<String>,
    pub role_id: Option<i64>,
    pub role_name: Option<String>,
    pub phone: Option<String>,
    pub login: Option<String>,
    pub access_mask: Option<i64>,
    pub user_type: Option<i64>,
    pub last_in: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for Employee {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("Employee")
            .field("user_id", &self.user_id)
            .field("name", &redacted(&self.name))
            .field("role_id", &self.role_id)
            .field("role_name", &self.role_name)
            .field("phone", &redacted(&self.phone))
            .field("login", &redacted(&self.login))
            .field("access_mask", &self.access_mask)
            .field("user_type", &self.user_type)
            .field("last_in", &redacted(&self.last_in))
            .field("extra_len", &extra_len)
            .finish()
    }
}

const EMPLOYEE_KNOWN: &[&str] = &[
    "user_id",
    "name",
    "role_id",
    "role_name",
    "phone",
    "login",
    "access_mask",
    "user_type",
    "last_in",
];

pub fn parse_employee(value: &Value) -> Result<Employee, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("employee is not an object"));
    };
    let Some(user_id) = obj.get("user_id").and_then(int_like) else {
        return Err(invalid("employee missing numeric user_id"));
    };
    Ok(Employee {
        user_id,
        name: opt_str(obj, "name"),
        role_id: opt_int(obj, "role_id")?,
        role_name: opt_str(obj, "role_name"),
        phone: opt_str(obj, "phone"),
        login: opt_str(obj, "login"),
        access_mask: opt_int(obj, "access_mask")?,
        user_type: opt_int(obj, "user_type")?,
        last_in: opt_str(obj, "last_in"),
        extra: collect_extra(obj, EMPLOYEE_KNOWN),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tablet {
    pub tablet_id: Option<String>,
    pub tablet_name: Option<String>,
    pub spot_id: Option<String>,
    pub type_: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

const TABLET_KNOWN: &[&str] = &["tablet_id", "tablet_name", "spot_id", "type"];

pub fn parse_tablet(value: &Value) -> Result<Tablet, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("tablet is not an object"));
    };
    Ok(Tablet {
        tablet_id: opt_str(obj, "tablet_id"),
        tablet_name: opt_str(obj, "tablet_name"),
        spot_id: opt_str(obj, "spot_id"),
        type_: opt_str(obj, "type"),
        extra: collect_extra(obj, TABLET_KNOWN),
    })
}

#[derive(Clone, PartialEq)]
pub struct AccessStorage {
    pub storage_id: Option<i64>,
    pub storage_name: Option<String>,
    pub storage_adress: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for AccessStorage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("AccessStorage")
            .field("storage_id", &self.storage_id)
            .field("storage_name", &redacted(&self.storage_name))
            .field("storage_adress", &redacted(&self.storage_adress))
            .field("extra_len", &extra_len)
            .finish()
    }
}

const ACCESS_STORAGE_KNOWN: &[&str] = &["storage_id", "storage_name", "storage_adress"];

pub fn parse_access_storage(value: &Value) -> Result<AccessStorage, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("access storage is not an object"));
    };
    Ok(AccessStorage {
        storage_id: opt_int(obj, "storage_id")?,
        storage_name: opt_str(obj, "storage_name"),
        storage_adress: opt_str(obj, "storage_adress"),
        extra: collect_extra(obj, ACCESS_STORAGE_KNOWN),
    })
}

#[derive(Clone, PartialEq)]
pub struct AccessSpot {
    pub spot_id: Option<String>,
    pub spot_name: Option<String>,
    pub spot_adress: Option<String>,
    pub storages: Vec<AccessStorage>,
    pub id_1c: Option<String>,
    pub lat: Option<Value>,
    pub lng: Option<Value>,
    pub name: Option<String>,
    pub region_id: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for AccessSpot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("AccessSpot")
            .field("spot_id", &self.spot_id)
            .field("spot_name", &redacted(&self.spot_name))
            .field("spot_adress", &redacted(&self.spot_adress))
            .field("storages_len", &self.storages.len())
            .field("id_1c", &self.id_1c)
            .field("lat", &self.lat)
            .field("lng", &self.lng)
            .field("name", &redacted(&self.name))
            .field("region_id", &self.region_id)
            .field("extra_len", &extra_len)
            .finish()
    }
}

const ACCESS_SPOT_KNOWN: &[&str] = &[
    "spot_id",
    "spot_name",
    "spot_adress",
    "storages",
    "id_1c",
    "lat",
    "lng",
    "name",
    "region_id",
];

pub fn parse_access_spot(value: &Value) -> Result<AccessSpot, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("access spot is not an object"));
    };
    let storages = match obj.get("storages") {
        None => Vec::new(),
        Some(v) if v.is_null() => Vec::new(),
        Some(Value::Array(items)) => items
            .iter()
            .map(parse_access_storage)
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err(invalid("access spot storages is present but not an array")),
    };
    Ok(AccessSpot {
        spot_id: opt_str(obj, "spot_id"),
        spot_name: opt_str(obj, "spot_name"),
        spot_adress: opt_str(obj, "spot_adress"),
        storages,
        id_1c: opt_str(obj, "id_1c"),
        lat: opt_value(obj, "lat"),
        lng: opt_value(obj, "lng"),
        name: opt_str(obj, "name"),
        region_id: opt_int(obj, "region_id")?,
        extra: collect_extra(obj, ACCESS_SPOT_KNOWN),
    })
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct CreateEmployeeParams {
    pub name: String,
    pub user_type: i64,
    pub pos_pass: Option<String>,
    pub login: Option<String>,
    pub pass: Option<String>,
}

impl std::fmt::Debug for CreateEmployeeParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Secret fields are never printed in diagnostics.
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        f.debug_struct("CreateEmployeeParams")
            .field("name", &self.name)
            .field("user_type", &self.user_type)
            .field("pos_pass", &redacted(&self.pos_pass))
            .field("login", &redacted(&self.login))
            .field("pass", &redacted(&self.pass))
            .finish()
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct UpdateEmployeeParams {
    pub user_id: i64,
    pub name: Option<String>,
    pub user_type: Option<i64>,
    pub pos_pass: Option<String>,
    pub login: Option<String>,
    pub pass: Option<String>,
}

impl std::fmt::Debug for UpdateEmployeeParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Secret fields are never printed in diagnostics.
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        f.debug_struct("UpdateEmployeeParams")
            .field("user_id", &self.user_id)
            .field("name", &self.name)
            .field("user_type", &self.user_type)
            .field("pos_pass", &redacted(&self.pos_pass))
            .field("login", &redacted(&self.login))
            .field("pass", &redacted(&self.pass))
            .finish()
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct UpdateTabletParams {
    pub spot_tablet_id: i64,
    pub spot_id: i64,
    pub spot_tablet_name: Option<String>,
    pub spot_code: Option<String>,
}

impl std::fmt::Debug for UpdateTabletParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The register password is never printed in diagnostics.
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        f.debug_struct("UpdateTabletParams")
            .field("spot_tablet_id", &self.spot_tablet_id)
            .field("spot_id", &self.spot_id)
            .field("spot_tablet_name", &self.spot_tablet_name)
            .field("spot_code", &redacted(&self.spot_code))
            .finish()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateSpotParams {
    pub spot_id: i64,
    pub spot_name: Option<String>,
}

#[cfg(test)]
mod tests;
