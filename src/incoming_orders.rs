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

fn opt_raw_value(obj: &Map<String, Value>, key: &str) -> Option<Value> {
    match obj.get(key) {
        None => None,
        Some(v) if v.is_null() => None,
        Some(v) => Some(v.clone()),
    }
}

fn put_str(map: &mut Map<String, Value>, key: &str, value: &Option<String>) {
    if let Some(value) = value {
        map.insert(key.to_string(), Value::String(value.clone()));
    }
}

fn put_int(map: &mut Map<String, Value>, key: &str, value: &Option<i64>) {
    if let Some(value) = value {
        map.insert(key.to_string(), Value::from(*value));
    }
}

fn put_bool(map: &mut Map<String, Value>, key: &str, value: &Option<bool>) {
    if let Some(value) = value {
        map.insert(key.to_string(), Value::Bool(*value));
    }
}

fn put_raw_value(map: &mut Map<String, Value>, key: &str, value: &Option<Value>) {
    if let Some(value) = value {
        map.insert(key.to_string(), value.clone());
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetIncomingOrdersParams {
    pub status: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub timezone: Option<String>,
}

impl GetIncomingOrdersParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(status) = self.status {
            pairs.push(("status".to_string(), status.to_string()));
        }
        if let Some(date_from) = &self.date_from {
            pairs.push(("date_from".to_string(), date_from.clone()));
        }
        if let Some(date_to) = &self.date_to {
            pairs.push(("date_to".to_string(), date_to.clone()));
        }
        if let Some(timezone) = &self.timezone {
            pairs.push(("timezone".to_string(), timezone.clone()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetOwnIncomingOrdersParams {
    pub status: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub timezone: Option<String>,
}

impl GetOwnIncomingOrdersParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(status) = self.status {
            pairs.push(("status".to_string(), status.to_string()));
        }
        if let Some(date_from) = &self.date_from {
            pairs.push(("date_from".to_string(), date_from.clone()));
        }
        if let Some(date_to) = &self.date_to {
            pairs.push(("date_to".to_string(), date_to.clone()));
        }
        if let Some(timezone) = &self.timezone {
            pairs.push(("timezone".to_string(), timezone.clone()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetReservationsParams {
    pub status: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub timezone: Option<String>,
}

impl GetReservationsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(status) = self.status {
            pairs.push(("status".to_string(), status.to_string()));
        }
        if let Some(date_from) = &self.date_from {
            pairs.push(("date_from".to_string(), date_from.clone()));
        }
        if let Some(date_to) = &self.date_to {
            pairs.push(("date_to".to_string(), date_to.clone()));
        }
        if let Some(timezone) = &self.timezone {
            pairs.push(("timezone".to_string(), timezone.clone()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetOwnReservationsParams {
    pub status: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub timezone: Option<String>,
}

impl GetOwnReservationsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(status) = self.status {
            pairs.push(("status".to_string(), status.to_string()));
        }
        if let Some(date_from) = &self.date_from {
            pairs.push(("date_from".to_string(), date_from.clone()));
        }
        if let Some(date_to) = &self.date_to {
            pairs.push(("date_to".to_string(), date_to.clone()));
        }
        if let Some(timezone) = &self.timezone {
            pairs.push(("timezone".to_string(), timezone.clone()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetIncomingOrderParams {
    pub incoming_order_id: Option<i64>,
    pub timezone: Option<String>,
}

impl GetIncomingOrderParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(incoming_order_id) = self.incoming_order_id {
            pairs.push((
                "incoming_order_id".to_string(),
                incoming_order_id.to_string(),
            ));
        }
        if let Some(timezone) = &self.timezone {
            pairs.push(("timezone".to_string(), timezone.clone()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetOwnIncomingOrderParams {
    pub incoming_order_id: Option<i64>,
    pub timezone: Option<String>,
}

impl GetOwnIncomingOrderParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(incoming_order_id) = self.incoming_order_id {
            pairs.push((
                "incoming_order_id".to_string(),
                incoming_order_id.to_string(),
            ));
        }
        if let Some(timezone) = &self.timezone {
            pairs.push(("timezone".to_string(), timezone.clone()));
        }
        pairs
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetTablesForReservationParams {
    pub spot_id: i64,
    pub date_reservation: String,
    pub duration: i64,
    pub guests_count: Option<i64>,
}

impl GetTablesForReservationParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = vec![
            ("spot_id".to_string(), self.spot_id.to_string()),
            (
                "date_reservation".to_string(),
                self.date_reservation.clone(),
            ),
            ("duration".to_string(), self.duration.to_string()),
        ];
        if let Some(guests_count) = self.guests_count {
            pairs.push(("guests_count".to_string(), guests_count.to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct ReservationTable {
    pub table_id: Option<i64>,
    pub table_num: Option<String>,
    pub spot_id: Option<i64>,
    pub hall_id: Option<i64>,
    pub table_capacity: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for ReservationTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("ReservationTable")
            .field("table_id", &self.table_id)
            .field("table_num", &self.table_num.as_ref().map(|_| "<redacted>"))
            .field("spot_id", &self.spot_id)
            .field("hall_id", &self.hall_id)
            .field("table_capacity", &self.table_capacity)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_reservation_table(value: &Value) -> Result<ReservationTable, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("reservation table is not an object"));
    };
    const KNOWN: &[&str] = &[
        "table_id",
        "table_num",
        "spot_id",
        "hall_id",
        "table_capacity",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(ReservationTable {
        table_id: opt_int(obj, "table_id")?,
        table_num: opt_str(obj, "table_num"),
        spot_id: opt_int(obj, "spot_id")?,
        hall_id: opt_int(obj, "hall_id")?,
        table_capacity: opt_int(obj, "table_capacity")?,
        extra,
    })
}

#[derive(Clone, PartialEq)]
pub struct IncomingOrderProduct {
    pub io_product_id: Option<i64>,
    pub product_id: Option<i64>,
    pub modificator_id: Option<i64>,
    pub modification: Option<Value>,
    pub incoming_order_id: Option<i64>,
    // Quantities arrive as integers or decimal strings (e.g. "1.0000000");
    // kept raw unless an integer, never coerced to a float.
    pub count: Option<RawNumber>,
    // Minor units where the wire gives an integer; kept raw otherwise.
    pub price: Option<RawNumber>,
    pub created_at: Option<String>,
    pub m: Option<RawNumber>,
    pub a: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for IncomingOrderProduct {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("IncomingOrderProduct")
            .field("io_product_id", &self.io_product_id)
            .field("product_id", &self.product_id)
            .field("modificator_id", &self.modificator_id)
            .field(
                "modification",
                &self.modification.as_ref().map(|_| "<redacted>"),
            )
            .field("incoming_order_id", &self.incoming_order_id)
            .field("count", &self.count)
            .field("price", &self.price)
            .field("created_at", &self.created_at)
            .field("m", &self.m)
            .field("a", &self.a)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_incoming_order_product(value: &Value) -> Result<IncomingOrderProduct, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("incoming order product is not an object"));
    };
    const KNOWN: &[&str] = &[
        "io_product_id",
        "product_id",
        "modificator_id",
        "modification",
        "incoming_order_id",
        "count",
        "price",
        "created_at",
        "m",
        "a",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(IncomingOrderProduct {
        io_product_id: opt_int(obj, "io_product_id")?,
        product_id: opt_int(obj, "product_id")?,
        modificator_id: opt_int(obj, "modificator_id")?,
        modification: opt_raw_value(obj, "modification"),
        incoming_order_id: opt_int(obj, "incoming_order_id")?,
        count: opt_raw_number(obj, "count")?,
        price: opt_raw_number(obj, "price")?,
        created_at: opt_str(obj, "created_at"),
        m: opt_raw_number(obj, "m")?,
        a: opt_raw_number(obj, "a")?,
        extra,
    })
}

#[derive(Clone, PartialEq)]
pub struct IncomingOrder {
    pub incoming_order_id: i64,
    pub type_: Option<i64>,
    pub spot_id: Option<i64>,
    pub status: Option<i64>,
    pub client_id: Option<i64>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub sex: Option<i64>,
    pub birthday: Option<String>,
    pub client_address_id: Option<i64>,
    pub client_address: Option<String>,
    pub address: Option<String>,
    pub comment: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub transaction_id: Option<i64>,
    pub table_id: Option<i64>,
    pub service_mode: Option<i64>,
    // Minor units where the wire gives an integer; kept raw otherwise.
    pub delivery_price: Option<RawNumber>,
    pub fiscal_spreading: Option<i64>,
    pub fiscal_method: Option<String>,
    pub delivery_time: Option<String>,
    pub date_reservation: Option<String>,
    pub duration: Option<i64>,
    pub products: Vec<IncomingOrderProduct>,
    pub promotion: Option<Value>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for IncomingOrder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("IncomingOrder")
            .field("incoming_order_id", &self.incoming_order_id)
            .field("type_", &self.type_)
            .field("spot_id", &self.spot_id)
            .field("status", &self.status)
            .field("client_id", &self.client_id)
            .field("first_name", &redacted(&self.first_name))
            .field("last_name", &redacted(&self.last_name))
            .field("phone", &redacted(&self.phone))
            .field("email", &redacted(&self.email))
            .field("sex", &self.sex)
            .field("birthday", &redacted(&self.birthday))
            .field("client_address_id", &self.client_address_id)
            .field("client_address", &redacted(&self.client_address))
            .field("address", &redacted(&self.address))
            .field("comment", &redacted(&self.comment))
            .field("created_at", &redacted(&self.created_at))
            .field("updated_at", &redacted(&self.updated_at))
            .field("transaction_id", &self.transaction_id)
            .field("table_id", &self.table_id)
            .field("service_mode", &self.service_mode)
            .field("delivery_price", &self.delivery_price)
            .field("fiscal_spreading", &self.fiscal_spreading)
            .field("fiscal_method", &self.fiscal_method)
            .field("delivery_time", &redacted(&self.delivery_time))
            .field("date_reservation", &redacted(&self.date_reservation))
            .field("duration", &self.duration)
            .field("products_len", &self.products.len())
            .field("promotion", &self.promotion.as_ref().map(|_| "<redacted>"))
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_incoming_order(value: &Value) -> Result<IncomingOrder, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("incoming order is not an object"));
    };
    let Some(incoming_order_id) = obj.get("incoming_order_id").and_then(int_like) else {
        return Err(invalid("incoming order missing numeric incoming_order_id"));
    };
    const KNOWN: &[&str] = &[
        "incoming_order_id",
        "type",
        "spot_id",
        "status",
        "client_id",
        "first_name",
        "last_name",
        "phone",
        "email",
        "sex",
        "birthday",
        "client_address_id",
        "client_address",
        "address",
        "comment",
        "created_at",
        "updated_at",
        "transaction_id",
        "table_id",
        "service_mode",
        "delivery_price",
        "fiscal_spreading",
        "fiscal_method",
        "delivery_time",
        "date_reservation",
        "duration",
        "products",
        "promotion",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    let products = match obj.get("products") {
        None => Vec::new(),
        Some(v) if v.is_null() => Vec::new(),
        Some(Value::Array(items)) => items
            .iter()
            .map(parse_incoming_order_product)
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => {
            return Err(invalid(
                "incoming order products is present but not an array",
            ))
        }
    };
    Ok(IncomingOrder {
        incoming_order_id,
        type_: opt_int(obj, "type")?,
        spot_id: opt_int(obj, "spot_id")?,
        status: opt_int(obj, "status")?,
        client_id: opt_int(obj, "client_id")?,
        first_name: opt_str(obj, "first_name"),
        last_name: opt_str(obj, "last_name"),
        phone: opt_str(obj, "phone"),
        email: opt_str(obj, "email"),
        sex: opt_int(obj, "sex")?,
        birthday: opt_str(obj, "birthday"),
        client_address_id: opt_int(obj, "client_address_id")?,
        client_address: opt_str(obj, "client_address"),
        address: opt_str(obj, "address"),
        comment: opt_str(obj, "comment"),
        created_at: opt_str(obj, "created_at"),
        updated_at: opt_str(obj, "updated_at"),
        transaction_id: opt_int(obj, "transaction_id")?,
        table_id: opt_int(obj, "table_id")?,
        service_mode: opt_int(obj, "service_mode")?,
        delivery_price: opt_raw_number(obj, "delivery_price")?,
        fiscal_spreading: opt_int(obj, "fiscal_spreading")?,
        fiscal_method: opt_str(obj, "fiscal_method"),
        delivery_time: opt_str(obj, "delivery_time"),
        date_reservation: opt_str(obj, "date_reservation"),
        duration: opt_int(obj, "duration")?,
        products,
        promotion: opt_raw_value(obj, "promotion"),
        extra,
    })
}

pub fn parse_created_incoming_order(
    envelope: &Value,
    operation: &'static str,
) -> Result<IncomingOrder, PosterError> {
    let unknown = || PosterError::OutcomeUnknown { operation };
    match envelope.get("response") {
        Some(response) => parse_incoming_order(response).map_err(|_| unknown()),
        None => Err(unknown()),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IncomingOrderProductInput {
    pub product_id: i64,
    pub count: i64,
    pub price: Option<i64>,
    pub modificator_id: Option<i64>,
    pub modification: Option<Value>,
    pub m: Option<i64>,
    pub a: Option<i64>,
}

impl IncomingOrderProductInput {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("product_id".to_string(), Value::from(self.product_id));
        map.insert("count".to_string(), Value::from(self.count));
        put_int(&mut map, "price", &self.price);
        put_int(&mut map, "modificator_id", &self.modificator_id);
        put_raw_value(&mut map, "modification", &self.modification);
        put_int(&mut map, "m", &self.m);
        put_int(&mut map, "a", &self.a);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateIncomingOrderParams {
    pub spot_id: i64,
    pub client_id: Option<i64>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub sex: Option<i64>,
    pub birthday: Option<String>,
    pub client_address_id: Option<i64>,
    pub client_address: Option<String>,
    pub service_mode: Option<i64>,
    // Minor units; whole number.
    pub delivery_price: Option<i64>,
    pub comment: Option<String>,
    pub products: Option<Vec<IncomingOrderProductInput>>,
    pub payment: Option<Value>,
    pub promotion: Option<Value>,
    pub delivery_time: Option<String>,
    pub skip_phone_validation: Option<bool>,
}

impl CreateIncomingOrderParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("spot_id".to_string(), Value::from(self.spot_id));
        put_int(&mut map, "client_id", &self.client_id);
        put_str(&mut map, "first_name", &self.first_name);
        put_str(&mut map, "last_name", &self.last_name);
        put_str(&mut map, "phone", &self.phone);
        put_str(&mut map, "email", &self.email);
        put_int(&mut map, "sex", &self.sex);
        put_str(&mut map, "birthday", &self.birthday);
        put_int(&mut map, "client_address_id", &self.client_address_id);
        put_str(&mut map, "client_address", &self.client_address);
        put_int(&mut map, "service_mode", &self.service_mode);
        put_int(&mut map, "delivery_price", &self.delivery_price);
        put_str(&mut map, "comment", &self.comment);
        if let Some(products) = &self.products {
            map.insert(
                "products".to_string(),
                Value::Array(products.iter().map(|p| p.json_body()).collect()),
            );
        }
        put_raw_value(&mut map, "payment", &self.payment);
        put_raw_value(&mut map, "promotion", &self.promotion);
        put_str(&mut map, "delivery_time", &self.delivery_time);
        put_bool(
            &mut map,
            "skip_phone_validation",
            &self.skip_phone_validation,
        );
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateReservationParams {
    pub spot_id: Option<i64>,
    pub type_: Option<i64>,
    pub table_id: Option<i64>,
    pub date_reservation: Option<String>,
    pub duration: Option<i64>,
    pub client_id: Option<i64>,
    pub phone: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub email: Option<String>,
    pub sex: Option<i64>,
    pub birthday: Option<String>,
    pub address: Option<String>,
    pub comment: Option<String>,
    pub skip_phone_validation: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetReservationParams {
    pub incoming_order_id: Option<i64>,
    pub timezone: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetOwnReservationParams {
    pub incoming_order_id: Option<i64>,
    pub timezone: Option<String>,
}

#[cfg(test)]
mod tests;
