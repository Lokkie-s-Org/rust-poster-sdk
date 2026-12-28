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

fn opt_int_or_empty_none(obj: &Map<String, Value>, key: &str) -> Result<Option<i64>, PosterError> {
    match obj.get(key) {
        None => Ok(None),
        Some(v) if v.is_null() => Ok(None),
        Some(Value::String(s)) if s.trim().is_empty() => Ok(None),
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

// Money and quantity values arrive as integers or numeric strings; a
// non-integer representation is kept verbatim rather than coerced to a float.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RawNumber {
    Integer(i64),
    Raw(Value),
}

/// True when `s` is a JSON number literal (optional minus, integer part,
/// optional fraction and exponent). Used to admit numeric strings into
/// `RawNumber::Raw` while rejecting objects, arrays, booleans and prose.
pub(crate) fn is_json_number_literal(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0;
    if i < bytes.len() && bytes[i] == b'-' {
        i += 1;
    }
    if i >= bytes.len() {
        return false;
    }
    if bytes[i] == b'0' {
        i += 1;
    } else if bytes[i].is_ascii_digit() {
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    } else {
        return false;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        let start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return false;
        }
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        i += 1;
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
            i += 1;
        }
        let start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return false;
        }
    }
    i == bytes.len()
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetManufacturesParams {
    pub num: Option<i64>,
    pub offset: Option<i64>,
}

impl GetManufacturesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(num) = self.num {
            pairs.push(("num".to_string(), num.to_string()));
        }
        if let Some(offset) = self.offset {
            pairs.push(("offset".to_string(), offset.to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetManufactureParams {
    pub manufacture_id: Option<i64>,
}

impl GetManufactureParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        match self.manufacture_id {
            Some(manufacture_id) => {
                vec![("manufacture_id".to_string(), manufacture_id.to_string())]
            }
            None => Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct ManufactureProduct {
    pub ingredient_id: Option<i64>,
    pub product_id: Option<i64>,
    pub product_name: Option<String>,
    pub product_num: Option<RawNumber>,
    pub type_: Option<i64>,
    pub deleted: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for ManufactureProduct {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("ManufactureProduct")
            .field("ingredient_id", &self.ingredient_id)
            .field("product_id", &self.product_id)
            .field(
                "product_name",
                &self.product_name.as_ref().map(|_| "<redacted>"),
            )
            .field("product_num", &self.product_num)
            .field("type_", &self.type_)
            .field("deleted", &self.deleted)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_manufacture_product(value: &Value) -> Result<ManufactureProduct, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("manufacture product is not an object"));
    };
    const KNOWN: &[&str] = &[
        "ingredient_id",
        "product_id",
        "product_name",
        "product_num",
        "type",
        "delete",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(ManufactureProduct {
        ingredient_id: opt_int(obj, "ingredient_id")?,
        product_id: opt_int(obj, "product_id")?,
        product_name: opt_str(obj, "product_name"),
        product_num: opt_raw_number(obj, "product_num")?,
        type_: opt_int(obj, "type")?,
        deleted: opt_int(obj, "delete")?,
        extra,
    })
}

#[derive(Clone, PartialEq)]
pub struct Manufacture {
    pub manufacture_id: i64,
    pub storage_name: Option<String>,
    pub storage_id: Option<i64>,
    pub user_id: Option<i64>,
    pub date: Option<String>,
    pub comment: Option<String>,
    pub sum: Option<RawNumber>,
    pub sum_netto: Option<RawNumber>,
    pub products: Vec<ManufactureProduct>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for Manufacture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("Manufacture")
            .field("manufacture_id", &self.manufacture_id)
            .field("storage_name", &redacted(&self.storage_name))
            .field("storage_id", &self.storage_id)
            .field("user_id", &self.user_id)
            .field("date", &redacted(&self.date))
            .field("comment", &redacted(&self.comment))
            .field("sum", &self.sum)
            .field("sum_netto", &self.sum_netto)
            .field("products_len", &self.products.len())
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_manufacture(value: &Value) -> Result<Manufacture, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("manufacture item is not an object"));
    };
    let Some(manufacture_id) = obj.get("manufacture_id").and_then(int_like) else {
        return Err(invalid("manufacture missing numeric manufacture_id"));
    };
    const KNOWN: &[&str] = &[
        "manufacture_id",
        "storage_name",
        "storage_id",
        "user_id",
        "date",
        "comment",
        "sum",
        "sum_netto",
        "products",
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
            .map(parse_manufacture_product)
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err(invalid("manufacture products is present but not an array")),
    };
    Ok(Manufacture {
        manufacture_id,
        storage_name: opt_str(obj, "storage_name"),
        storage_id: opt_int(obj, "storage_id")?,
        user_id: opt_int(obj, "user_id")?,
        date: opt_str(obj, "date"),
        comment: opt_str(obj, "comment"),
        sum: opt_raw_number(obj, "sum")?,
        sum_netto: opt_raw_number(obj, "sum_netto")?,
        products,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetManufacturesWriteOffsParams {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub per_page: Option<i64>,
    pub page: Option<i64>,
}

impl GetManufacturesWriteOffsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(date_from) = &self.date_from {
            pairs.push(("date_from".to_string(), date_from.clone()));
        }
        if let Some(date_to) = &self.date_to {
            pairs.push(("date_to".to_string(), date_to.clone()));
        }
        if let Some(per_page) = self.per_page {
            pairs.push(("per_page".to_string(), per_page.to_string()));
        }
        if let Some(page) = self.page {
            pairs.push(("page".to_string(), page.to_string()));
        }
        pairs
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct WriteOffsPageInfo {
    pub per_page: Option<i64>,
    pub page: Option<i64>,
    pub count: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for WriteOffsPageInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WriteOffsPageInfo")
            .field("per_page", &self.per_page)
            .field("page", &self.page)
            .field("count", &self.count)
            .field("extra_len", &self.extra.len())
            .finish()
    }
}

fn parse_write_offs_page_info(value: &Value) -> Result<WriteOffsPageInfo, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "write-offs page info is not an object".to_string(),
        });
    };
    const KNOWN: &[&str] = &["per_page", "page", "count"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(WriteOffsPageInfo {
        per_page: opt_int(obj, "per_page")?,
        page: opt_int(obj, "page")?,
        count: opt_int(obj, "count")?,
        extra,
    })
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct ManufactureWriteOff {
    pub ingredient_id: Option<i64>,
    pub type_: Option<i64>,
    pub weight: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for ManufactureWriteOff {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ManufactureWriteOff")
            .field("ingredient_id", &self.ingredient_id)
            .field("type_", &self.type_)
            .field("weight", &self.weight)
            .field("extra_len", &self.extra.len())
            .finish()
    }
}

fn parse_manufacture_write_off(value: &Value) -> Result<ManufactureWriteOff, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "manufacture write-off is not an object".to_string(),
        });
    };
    const KNOWN: &[&str] = &["ingredient_id", "type", "weight"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(ManufactureWriteOff {
        ingredient_id: opt_int(obj, "ingredient_id")?,
        type_: opt_int(obj, "type")?,
        weight: opt_raw_number(obj, "weight")?,
        extra,
    })
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct ManufactureWriteOffProduct {
    pub product_id: Option<i64>,
    pub type_: Option<i64>,
    pub num: Option<RawNumber>,
    pub sum: Option<RawNumber>,
    pub sum_netto: Option<RawNumber>,
    pub is_fiscal: Option<i64>,
    pub write_offs: Vec<ManufactureWriteOff>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for ManufactureWriteOffProduct {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ManufactureWriteOffProduct")
            .field("product_id", &self.product_id)
            .field("type_", &self.type_)
            .field("num", &self.num)
            .field("sum", &self.sum)
            .field("sum_netto", &self.sum_netto)
            .field("is_fiscal", &self.is_fiscal)
            .field("write_offs_len", &self.write_offs.len())
            .field("extra_len", &self.extra.len())
            .finish()
    }
}

fn parse_write_off_product(value: &Value) -> Result<ManufactureWriteOffProduct, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("write-offs product is not an object"));
    };
    const KNOWN: &[&str] = &[
        "product_id",
        "type",
        "num",
        "sum",
        "sum_netto",
        "is_fiscal",
        "write_offs",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    let write_offs = match obj.get("write_offs") {
        None => Vec::new(),
        Some(v) if v.is_null() => Vec::new(),
        Some(Value::Array(items)) => items
            .iter()
            .map(parse_manufacture_write_off)
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err(invalid("write-offs write_offs is present but not an array")),
    };
    Ok(ManufactureWriteOffProduct {
        product_id: opt_int(obj, "product_id")?,
        type_: opt_int(obj, "type")?,
        num: opt_raw_number(obj, "num")?,
        sum: opt_raw_number(obj, "sum")?,
        sum_netto: opt_raw_number(obj, "sum_netto")?,
        is_fiscal: opt_int(obj, "is_fiscal")?,
        write_offs,
        extra,
    })
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct ManufactureWriteOffEntry {
    pub manufacture_id: Option<i64>,
    pub storage_id: Option<i64>,
    pub date: Option<String>,
    pub products: Vec<ManufactureWriteOffProduct>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for ManufactureWriteOffEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        f.debug_struct("ManufactureWriteOffEntry")
            .field("manufacture_id", &self.manufacture_id)
            .field("storage_id", &self.storage_id)
            .field("date", &redacted(&self.date))
            .field("products_len", &self.products.len())
            .field("extra_len", &self.extra.len())
            .finish()
    }
}

fn parse_write_off_entry(value: &Value) -> Result<ManufactureWriteOffEntry, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("write-offs entry is not an object"));
    };
    const KNOWN: &[&str] = &["manufacture_id", "storage_id", "date", "products"];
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
            .map(parse_write_off_product)
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err(invalid("write-offs products is present but not an array")),
    };
    Ok(ManufactureWriteOffEntry {
        manufacture_id: opt_int(obj, "manufacture_id")?,
        storage_id: opt_int(obj, "storage_id")?,
        date: opt_str(obj, "date"),
        products,
        extra,
    })
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct ManufacturesWriteOffs {
    pub count: Option<i64>,
    pub page: Option<WriteOffsPageInfo>,
    pub data: Vec<ManufactureWriteOffEntry>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for ManufacturesWriteOffs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ManufacturesWriteOffs")
            .field("count", &self.count)
            .field("page", &self.page.is_some())
            .field("data_len", &self.data.len())
            .field("extra_len", &self.extra.len())
            .finish()
    }
}

pub fn parse_manufactures_write_offs(value: &Value) -> Result<ManufacturesWriteOffs, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("write-offs response is not an object"));
    };
    const KNOWN: &[&str] = &["count", "page", "data"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    let page = match obj.get("page") {
        None => None,
        Some(v) if v.is_null() => None,
        Some(v) => Some(parse_write_offs_page_info(v)?),
    };
    let data = match obj.get("data") {
        None => Vec::new(),
        Some(v) if v.is_null() => Vec::new(),
        Some(Value::Array(items)) => items
            .iter()
            .map(parse_write_off_entry)
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err(invalid("write-offs data is present but not an array")),
    };
    Ok(ManufacturesWriteOffs {
        count: opt_int(obj, "count")?,
        page,
        data,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ManufactureProductInput {
    pub id: Option<i64>,
    pub type_: Option<i64>,
    pub num: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl ManufactureProductInput {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "id", &self.id);
        put_int(&mut map, "type", &self.type_);
        put_int(&mut map, "num", &self.num);
        for (k, v) in &self.extra {
            map.entry(k.clone()).or_insert_with(|| v.clone());
        }
        Value::Object(map)
    }
}

fn put_products(map: &mut Map<String, Value>, products: &Option<Vec<ManufactureProductInput>>) {
    if let Some(products) = products {
        map.insert(
            "products".to_string(),
            Value::Array(products.iter().map(|p| p.json_body()).collect()),
        );
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateManufactureParams {
    pub date: Option<String>,
    pub storage_id: Option<i64>,
    pub products: Option<Vec<ManufactureProductInput>>,
}

impl CreateManufactureParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_str(&mut map, "date", &self.date);
        put_int(&mut map, "storage_id", &self.storage_id);
        put_products(&mut map, &self.products);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateManufactureParams {
    pub manufacture_id: Option<i64>,
    pub date: Option<String>,
    pub storage_id: Option<i64>,
    pub products: Option<Vec<ManufactureProductInput>>,
}

impl UpdateManufactureParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "manufacture_id", &self.manufacture_id);
        put_str(&mut map, "date", &self.date);
        put_int(&mut map, "storage_id", &self.storage_id);
        put_products(&mut map, &self.products);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteManufactureParams {
    pub manufacture_id: i64,
}

impl DeleteManufactureParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "manufacture_id".to_string(),
            Value::from(self.manufacture_id),
        );
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetMovesParams {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

impl GetMovesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(date_from) = &self.date_from {
            pairs.push(("dateFrom".to_string(), date_from.clone()));
        }
        if let Some(date_to) = &self.date_to {
            pairs.push(("dateTo".to_string(), date_to.clone()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetMoveParams {
    pub move_id: Option<i64>,
    pub timezone: Option<String>,
}

impl GetMoveParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(move_id) = self.move_id {
            pairs.push(("move_id".to_string(), move_id.to_string()));
        }
        if let Some(timezone) = &self.timezone {
            pairs.push(("timezone".to_string(), timezone.clone()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct MoveIngredient {
    pub link_id: Option<i64>,
    pub ingredient_id: Option<i64>,
    pub product_id: Option<i64>,
    pub ingredient_num: Option<RawNumber>,
    pub ingredient_sum: Option<RawNumber>,
    pub ingredient_sum_netto: Option<RawNumber>,
    pub type_: Option<i64>,
    pub write_off_id: Option<i64>,
    pub packing_id: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for MoveIngredient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("MoveIngredient")
            .field("link_id", &self.link_id)
            .field("ingredient_id", &self.ingredient_id)
            .field("product_id", &self.product_id)
            .field("ingredient_num", &self.ingredient_num)
            .field("ingredient_sum", &self.ingredient_sum)
            .field("ingredient_sum_netto", &self.ingredient_sum_netto)
            .field("type_", &self.type_)
            .field("write_off_id", &self.write_off_id)
            .field("packing_id", &self.packing_id)
            .field("extra_len", &extra_len)
            .finish()
    }
}

fn parse_move_ingredient(value: &Value) -> Result<MoveIngredient, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("move ingredient is not an object"));
    };
    const KNOWN: &[&str] = &[
        "link_id",
        "ingredient_id",
        "product_id",
        "ingredient_num",
        "ingredient_sum",
        "ingredient_sum_netto",
        "type",
        "write_off_id",
        "packing_id",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(MoveIngredient {
        link_id: opt_int(obj, "link_id")?,
        ingredient_id: opt_int(obj, "ingredient_id")?,
        product_id: opt_int(obj, "product_id")?,
        ingredient_num: opt_raw_number(obj, "ingredient_num")?,
        ingredient_sum: opt_raw_number(obj, "ingredient_sum")?,
        ingredient_sum_netto: opt_raw_number(obj, "ingredient_sum_netto")?,
        type_: opt_int(obj, "type")?,
        write_off_id: opt_int(obj, "write_off_id")?,
        packing_id: opt_int(obj, "packing_id")?,
        extra,
    })
}

#[derive(Clone, PartialEq)]
pub struct Move {
    pub moving_id: i64,
    pub date: Option<String>,
    pub from_storage: Option<i64>,
    pub from_storage_name: Option<String>,
    pub to_storage: Option<i64>,
    pub to_storage_name: Option<String>,
    pub user_id: Option<i64>,
    pub user_name: Option<String>,
    pub sum: Option<RawNumber>,
    pub sum_netto: Option<RawNumber>,
    pub comment: Option<String>,
    pub deleted: Option<i64>,
    pub ingredients: Vec<MoveIngredient>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("Move")
            .field("moving_id", &self.moving_id)
            .field("date", &redacted(&self.date))
            .field("from_storage", &self.from_storage)
            .field("from_storage_name", &redacted(&self.from_storage_name))
            .field("to_storage", &self.to_storage)
            .field("to_storage_name", &redacted(&self.to_storage_name))
            .field("user_id", &self.user_id)
            .field("user_name", &redacted(&self.user_name))
            .field("sum", &self.sum)
            .field("sum_netto", &self.sum_netto)
            .field("comment", &redacted(&self.comment))
            .field("deleted", &self.deleted)
            .field("ingredients_len", &self.ingredients.len())
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_move(value: &Value) -> Result<Move, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("move item is not an object"));
    };
    let Some(moving_id) = obj.get("moving_id").and_then(int_like) else {
        return Err(invalid("move missing numeric moving_id"));
    };
    const KNOWN: &[&str] = &[
        "moving_id",
        "date",
        "from_storage",
        "from_storage_name",
        "to_storage",
        "to_storage_name",
        "user_id",
        "user_name",
        "sum",
        "sum_netto",
        "comment",
        "delete",
        "ingredients",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    let ingredients = match obj.get("ingredients") {
        None => Vec::new(),
        Some(v) if v.is_null() => Vec::new(),
        Some(Value::Array(items)) => items
            .iter()
            .map(parse_move_ingredient)
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err(invalid("move ingredients is present but not an array")),
    };
    Ok(Move {
        moving_id,
        date: opt_str(obj, "date"),
        from_storage: opt_int(obj, "from_storage")?,
        from_storage_name: opt_str(obj, "from_storage_name"),
        to_storage: opt_int(obj, "to_storage")?,
        to_storage_name: opt_str(obj, "to_storage_name"),
        user_id: opt_int(obj, "user_id")?,
        user_name: opt_str(obj, "user_name"),
        sum: opt_raw_number(obj, "sum")?,
        sum_netto: opt_raw_number(obj, "sum_netto")?,
        comment: opt_str(obj, "comment"),
        deleted: opt_int(obj, "delete")?,
        ingredients,
        extra,
    })
}

fn put_raw_number(map: &mut Map<String, Value>, key: &str, value: &Option<RawNumber>) {
    if let Some(value) = value {
        let wire = match value {
            RawNumber::Integer(n) => Value::from(*n),
            RawNumber::Raw(v) => v.clone(),
        };
        map.insert(key.to_string(), wire);
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MovingInput {
    pub moving_id: Option<i64>,
    pub date: Option<String>,
    pub from_storage: Option<i64>,
    pub to_storage: Option<i64>,
    pub comment: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl MovingInput {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "moving_id", &self.moving_id);
        put_str(&mut map, "date", &self.date);
        put_int(&mut map, "from_storage", &self.from_storage);
        put_int(&mut map, "to_storage", &self.to_storage);
        put_str(&mut map, "comment", &self.comment);
        for (k, v) in &self.extra {
            map.entry(k.clone()).or_insert_with(|| v.clone());
        }
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MovingIngredientInput {
    pub id: Option<i64>,
    pub type_: Option<i64>,
    pub num: Option<RawNumber>,
    pub sum: Option<RawNumber>,
    pub reason: Option<String>,
    pub packing: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl MovingIngredientInput {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "id", &self.id);
        put_int(&mut map, "type", &self.type_);
        put_raw_number(&mut map, "num", &self.num);
        put_raw_number(&mut map, "sum", &self.sum);
        put_str(&mut map, "reason", &self.reason);
        put_int(&mut map, "packing", &self.packing);
        for (k, v) in &self.extra {
            map.entry(k.clone()).or_insert_with(|| v.clone());
        }
        Value::Object(map)
    }
}

fn moving_body(moving: &MovingInput, ingredient: &Option<Vec<MovingIngredientInput>>) -> Value {
    let mut map = Map::new();
    map.insert("moving".to_string(), moving.json_body());
    if let Some(items) = ingredient {
        map.insert(
            "ingredient".to_string(),
            Value::Array(items.iter().map(|i| i.json_body()).collect()),
        );
    }
    Value::Object(map)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateMovingParams {
    pub moving: MovingInput,
    pub ingredient: Option<Vec<MovingIngredientInput>>,
}

impl CreateMovingParams {
    pub fn json_body(&self) -> Value {
        moving_body(&self.moving, &self.ingredient)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateMovingParams {
    pub moving: MovingInput,
    pub ingredient: Option<Vec<MovingIngredientInput>>,
}

impl UpdateMovingParams {
    pub fn json_body(&self) -> Value {
        moving_body(&self.moving, &self.ingredient)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteMovingParams {
    pub moving_id: i64,
}

impl DeleteMovingParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("moving_id".to_string(), Value::from(self.moving_id));
        Value::Object(map)
    }
}

// An id ack is confirmed only by a decodable success of 1 together with a
// decodable numeric response. A present success of any other value
// (including null, 0 or a string) and a missing success are unknown
// outcomes, matching the bool-ack treatment.
pub fn parse_success_id_ack(envelope: &Value, operation: &'static str) -> Result<i64, PosterError> {
    if envelope.get("success").and_then(int_like) != Some(1) {
        return Err(PosterError::OutcomeUnknown { operation });
    }
    envelope
        .get("response")
        .and_then(int_like)
        .ok_or(PosterError::OutcomeUnknown { operation })
}

pub fn parse_success_bool_ack(
    envelope: &Value,
    operation: &'static str,
) -> Result<bool, PosterError> {
    match envelope.get("success").and_then(int_like) {
        Some(1) => Ok(true),
        Some(0) => Ok(false),
        _ => Err(PosterError::OutcomeUnknown { operation }),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetSuppliesParams {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl GetSuppliesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(date_from) = &self.date_from {
            pairs.push(("dateFrom".to_string(), date_from.clone()));
        }
        if let Some(date_to) = &self.date_to {
            pairs.push(("dateTo".to_string(), date_to.clone()));
        }
        if let Some(limit) = self.limit {
            pairs.push(("limit".to_string(), limit.to_string()));
        }
        if let Some(offset) = self.offset {
            pairs.push(("offset".to_string(), offset.to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct Supply {
    pub supply_id: i64,
    pub storage_id: Option<i64>,
    pub supplier_id: Option<i64>,
    pub date: Option<String>,
    pub account_id: Option<i64>,
    pub supply_sum: Option<RawNumber>,
    pub supply_sum_netto: Option<RawNumber>,
    pub supply_comment: Option<String>,
    pub storage_name: Option<String>,
    pub supplier_name: Option<String>,
    pub deleted: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for Supply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("Supply")
            .field("supply_id", &self.supply_id)
            .field("storage_id", &self.storage_id)
            .field("supplier_id", &self.supplier_id)
            .field("date", &redacted(&self.date))
            .field("account_id", &self.account_id)
            .field("supply_sum", &self.supply_sum)
            .field("supply_sum_netto", &self.supply_sum_netto)
            .field("supply_comment", &redacted(&self.supply_comment))
            .field("storage_name", &redacted(&self.storage_name))
            .field("supplier_name", &redacted(&self.supplier_name))
            .field("deleted", &self.deleted)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_supply(value: &Value) -> Result<Supply, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("supply item is not an object"));
    };
    let Some(supply_id) = obj.get("supply_id").and_then(int_like) else {
        return Err(invalid("supply missing numeric supply_id"));
    };
    const KNOWN: &[&str] = &[
        "supply_id",
        "storage_id",
        "supplier_id",
        "date",
        "account_id",
        "supply_sum",
        "supply_sum_netto",
        "supply_comment",
        "storage_name",
        "supplier_name",
        "delete",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(Supply {
        supply_id,
        storage_id: opt_int(obj, "storage_id")?,
        supplier_id: opt_int(obj, "supplier_id")?,
        date: opt_str(obj, "date"),
        account_id: opt_int_or_empty_none(obj, "account_id")?,
        supply_sum: opt_raw_number(obj, "supply_sum")?,
        supply_sum_netto: opt_raw_number(obj, "supply_sum_netto")?,
        supply_comment: opt_str(obj, "supply_comment"),
        storage_name: opt_str(obj, "storage_name"),
        supplier_name: opt_str(obj, "supplier_name"),
        deleted: opt_int(obj, "delete")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetSupplyParams {
    pub supply_id: Option<i64>,
}

impl GetSupplyParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        match self.supply_id {
            Some(supply_id) => vec![("supply_id".to_string(), supply_id.to_string())],
            None => Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct SupplyIngredient {
    pub ingredient_id: Option<i64>,
    pub product_id: Option<i64>,
    pub supply_ingredient_num: Option<RawNumber>,
    pub supply_ingredient_sum: Option<RawNumber>,
    pub ingredient_name: Option<String>,
    pub ingredient_unit: Option<String>,
    pub pack_id: Option<i64>,
    pub type_: Option<i64>,
    pub ing_delete: Option<i64>,
    pub tax_id: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for SupplyIngredient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("SupplyIngredient")
            .field("ingredient_id", &self.ingredient_id)
            .field("product_id", &self.product_id)
            .field("supply_ingredient_num", &self.supply_ingredient_num)
            .field("supply_ingredient_sum", &self.supply_ingredient_sum)
            .field(
                "ingredient_name",
                &self.ingredient_name.as_ref().map(|_| "<redacted>"),
            )
            .field("ingredient_unit", &self.ingredient_unit)
            .field("pack_id", &self.pack_id)
            .field("type_", &self.type_)
            .field("ing_delete", &self.ing_delete)
            .field("tax_id", &self.tax_id)
            .field("extra_len", &extra_len)
            .finish()
    }
}

fn parse_supply_ingredient(value: &Value) -> Result<SupplyIngredient, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("supply ingredient is not an object"));
    };
    const KNOWN: &[&str] = &[
        "ingredient_id",
        "product_id",
        "supply_ingredient_num",
        "supply_ingredient_sum",
        "ingredient_name",
        "ingredient_unit",
        "pack_id",
        "type",
        "ing_delete",
        "tax_id",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(SupplyIngredient {
        ingredient_id: opt_int(obj, "ingredient_id")?,
        product_id: opt_int(obj, "product_id")?,
        supply_ingredient_num: opt_raw_number(obj, "supply_ingredient_num")?,
        supply_ingredient_sum: opt_raw_number(obj, "supply_ingredient_sum")?,
        ingredient_name: opt_str(obj, "ingredient_name"),
        ingredient_unit: opt_str(obj, "ingredient_unit"),
        pack_id: opt_int(obj, "pack_id")?,
        type_: opt_int(obj, "type")?,
        ing_delete: opt_int(obj, "ing_delete")?,
        tax_id: opt_int(obj, "tax_id")?,
        extra,
    })
}

#[derive(Clone, PartialEq)]
pub struct SupplyDetail {
    pub supply_id: i64,
    pub in_inventory: Option<i64>,
    pub storage_id: Option<i64>,
    pub supplier_id: Option<i64>,
    pub date: Option<String>,
    pub account_id: Option<i64>,
    pub supply_sum: Option<RawNumber>,
    pub supply_comment: Option<String>,
    pub storage_name: Option<String>,
    pub supplier_name: Option<String>,
    pub ingredients: Vec<SupplyIngredient>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for SupplyDetail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("SupplyDetail")
            .field("supply_id", &self.supply_id)
            .field("in_inventory", &self.in_inventory)
            .field("storage_id", &self.storage_id)
            .field("supplier_id", &self.supplier_id)
            .field("date", &redacted(&self.date))
            .field("account_id", &self.account_id)
            .field("supply_sum", &self.supply_sum)
            .field("supply_comment", &redacted(&self.supply_comment))
            .field("storage_name", &redacted(&self.storage_name))
            .field("supplier_name", &redacted(&self.supplier_name))
            .field("ingredients_len", &self.ingredients.len())
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_supply_detail(value: &Value) -> Result<SupplyDetail, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("supply detail is not an object"));
    };
    let Some(supply_id) = obj.get("supply_id").and_then(int_like) else {
        return Err(invalid("supply detail missing numeric supply_id"));
    };
    const KNOWN: &[&str] = &[
        "supply_id",
        "in_inventory",
        "storage_id",
        "supplier_id",
        "date",
        "account_id",
        "supply_sum",
        "supply_comment",
        "storage_name",
        "supplier_name",
        "ingredients",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    let ingredients = match obj.get("ingredients") {
        None => Vec::new(),
        Some(v) if v.is_null() => Vec::new(),
        Some(Value::Array(items)) => items
            .iter()
            .map(parse_supply_ingredient)
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err(invalid("supply ingredients is present but not an array")),
    };
    Ok(SupplyDetail {
        supply_id,
        in_inventory: opt_int(obj, "in_inventory")?,
        storage_id: opt_int(obj, "storage_id")?,
        supplier_id: opt_int(obj, "supplier_id")?,
        date: opt_str(obj, "date"),
        account_id: opt_int_or_empty_none(obj, "account_id")?,
        supply_sum: opt_raw_number(obj, "supply_sum")?,
        supply_comment: opt_str(obj, "supply_comment"),
        storage_name: opt_str(obj, "storage_name"),
        supplier_name: opt_str(obj, "supplier_name"),
        ingredients,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetSupplyIngredientsParams {
    pub supply_id: Option<i64>,
}

impl GetSupplyIngredientsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        match self.supply_id {
            Some(supply_id) => vec![("supply_id".to_string(), supply_id.to_string())],
            None => Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct SupplyIngredientEntry {
    pub ingredient_id: Option<i64>,
    pub supply_ingredient_num: Option<RawNumber>,
    pub supply_ingredient_sum: Option<RawNumber>,
    pub supply_ingredient_sum_netto: Option<RawNumber>,
    pub ingredient_name: Option<String>,
    pub ingredient_unit: Option<String>,
    pub tax_id: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for SupplyIngredientEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("SupplyIngredientEntry")
            .field("ingredient_id", &self.ingredient_id)
            .field("supply_ingredient_num", &self.supply_ingredient_num)
            .field("supply_ingredient_sum", &self.supply_ingredient_sum)
            .field(
                "supply_ingredient_sum_netto",
                &self.supply_ingredient_sum_netto,
            )
            .field(
                "ingredient_name",
                &self.ingredient_name.as_ref().map(|_| "<redacted>"),
            )
            .field("ingredient_unit", &self.ingredient_unit)
            .field("tax_id", &self.tax_id)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_supply_ingredient_entry(value: &Value) -> Result<SupplyIngredientEntry, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("supply ingredient entry is not an object"));
    };
    const KNOWN: &[&str] = &[
        "ingredient_id",
        "supply_ingredient_num",
        "supply_ingredient_sum",
        "supply_ingredient_sum_netto",
        "ingredient_name",
        "ingredient_unit",
        "tax_id",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(SupplyIngredientEntry {
        ingredient_id: opt_int(obj, "ingredient_id")?,
        supply_ingredient_num: opt_raw_number(obj, "supply_ingredient_num")?,
        supply_ingredient_sum: opt_raw_number(obj, "supply_ingredient_sum")?,
        supply_ingredient_sum_netto: opt_raw_number(obj, "supply_ingredient_sum_netto")?,
        ingredient_name: opt_str(obj, "ingredient_name"),
        ingredient_unit: opt_str(obj, "ingredient_unit"),
        tax_id: opt_int(obj, "tax_id")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetSuppliersParams {
    pub id_1c: Option<bool>,
}

impl GetSuppliersParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        if self.id_1c == Some(true) {
            vec![("id_1c".to_string(), "true".to_string())]
        } else {
            Vec::new()
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Supplier {
    pub supplier_id: i64,
    pub supplier_name: Option<String>,
    pub supplier_phone: Option<String>,
    pub supplier_adress: Option<String>,
    pub supplier_comment: Option<String>,
    pub supplier_code: Option<String>,
    pub supplier_tin: Option<String>,
    pub deleted: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for Supplier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("Supplier")
            .field("supplier_id", &self.supplier_id)
            .field("supplier_name", &redacted(&self.supplier_name))
            .field("supplier_phone", &redacted(&self.supplier_phone))
            .field("supplier_adress", &redacted(&self.supplier_adress))
            .field("supplier_comment", &redacted(&self.supplier_comment))
            .field("supplier_code", &redacted(&self.supplier_code))
            .field("supplier_tin", &redacted(&self.supplier_tin))
            .field("deleted", &self.deleted)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_supplier(value: &Value) -> Result<Supplier, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("supplier item is not an object"));
    };
    let Some(supplier_id) = obj.get("supplier_id").and_then(int_like) else {
        return Err(invalid("supplier missing numeric supplier_id"));
    };
    const KNOWN: &[&str] = &[
        "supplier_id",
        "supplier_name",
        "supplier_phone",
        "supplier_adress",
        "supplier_comment",
        "supplier_code",
        "supplier_tin",
        "delete",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(Supplier {
        supplier_id,
        supplier_name: opt_str(obj, "supplier_name"),
        supplier_phone: opt_str(obj, "supplier_phone"),
        supplier_adress: opt_str(obj, "supplier_adress"),
        supplier_comment: opt_str(obj, "supplier_comment"),
        supplier_code: opt_str(obj, "supplier_code"),
        supplier_tin: opt_str(obj, "supplier_tin"),
        deleted: opt_int(obj, "delete")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SupplyInput {
    pub supply_id: Option<i64>,
    pub date: Option<String>,
    pub supplier_id: Option<i64>,
    pub storage_id: Option<i64>,
    pub supply_comment: Option<String>,
    pub account_id: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl SupplyInput {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "supply_id", &self.supply_id);
        put_str(&mut map, "date", &self.date);
        put_int(&mut map, "supplier_id", &self.supplier_id);
        put_int(&mut map, "storage_id", &self.storage_id);
        put_str(&mut map, "supply_comment", &self.supply_comment);
        put_int(&mut map, "account_id", &self.account_id);
        for (k, v) in &self.extra {
            map.entry(k.clone()).or_insert_with(|| v.clone());
        }
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SupplyIngredientInput {
    pub id: Option<i64>,
    pub type_: Option<i64>,
    pub num: Option<RawNumber>,
    pub sum: Option<RawNumber>,
    pub packing: Option<i64>,
    pub tax_id: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl SupplyIngredientInput {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "id", &self.id);
        put_int(&mut map, "type", &self.type_);
        put_raw_number(&mut map, "num", &self.num);
        put_raw_number(&mut map, "sum", &self.sum);
        put_int(&mut map, "packing", &self.packing);
        put_int(&mut map, "tax_id", &self.tax_id);
        for (k, v) in &self.extra {
            map.entry(k.clone()).or_insert_with(|| v.clone());
        }
        Value::Object(map)
    }
}

fn supply_body(supply: &SupplyInput, ingredient: &Option<Vec<SupplyIngredientInput>>) -> Value {
    let mut map = Map::new();
    map.insert("supply".to_string(), supply.json_body());
    if let Some(items) = ingredient {
        map.insert(
            "ingredient".to_string(),
            Value::Array(items.iter().map(|i| i.json_body()).collect()),
        );
    }
    Value::Object(map)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateSupplyParams {
    pub supply: SupplyInput,
    pub ingredient: Option<Vec<SupplyIngredientInput>>,
}

impl CreateSupplyParams {
    pub fn json_body(&self) -> Value {
        supply_body(&self.supply, &self.ingredient)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateSupplyParams {
    pub supply: SupplyInput,
    pub ingredient: Option<Vec<SupplyIngredientInput>>,
}

impl UpdateSupplyParams {
    pub fn json_body(&self) -> Value {
        supply_body(&self.supply, &self.ingredient)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteSupplyParams {
    pub supply_id: i64,
}

impl DeleteSupplyParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("supply_id".to_string(), Value::from(self.supply_id));
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateSupplierParams {
    pub supplier_name: Option<String>,
    pub supplier_adress: Option<String>,
    pub supplier_phone: Option<String>,
    pub supplier_code: Option<String>,
    pub supplier_tin: Option<String>,
    pub supplier_comment: Option<String>,
}

impl CreateSupplierParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_str(&mut map, "supplier_name", &self.supplier_name);
        put_str(&mut map, "supplier_adress", &self.supplier_adress);
        put_str(&mut map, "supplier_phone", &self.supplier_phone);
        put_str(&mut map, "supplier_code", &self.supplier_code);
        put_str(&mut map, "supplier_tin", &self.supplier_tin);
        put_str(&mut map, "supplier_comment", &self.supplier_comment);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetIngredientWriteOffParams {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub storage_id: Option<i64>,
    pub ingredient_id: Option<i64>,
}

impl GetIngredientWriteOffParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(date_from) = &self.date_from {
            pairs.push(("dateFrom".to_string(), date_from.clone()));
        }
        if let Some(date_to) = &self.date_to {
            pairs.push(("dateTo".to_string(), date_to.clone()));
        }
        if let Some(storage_id) = self.storage_id {
            pairs.push(("storage_id".to_string(), storage_id.to_string()));
        }
        if let Some(ingredient_id) = self.ingredient_id {
            pairs.push(("ingredient_id".to_string(), ingredient_id.to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct IngredientWriteOff {
    pub write_off_id: i64,
    pub transaction_id: Option<i64>,
    pub storage_id: Option<i64>,
    pub to_storage: Option<i64>,
    pub ingredient_id: Option<i64>,
    pub product_id: Option<i64>,
    pub modificator_id: Option<i64>,
    pub prepack_id: Option<i64>,
    pub tr_product_id: Option<i64>,
    pub weight: Option<RawNumber>,
    pub cost: Option<RawNumber>,
    pub cost_netto: Option<RawNumber>,
    pub user_id: Option<i64>,
    pub type_: Option<i64>,
    pub time: Option<String>,
    pub date: Option<String>,
    pub unit: Option<String>,
    pub product_name: Option<String>,
    pub name: Option<String>,
    pub reason: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for IngredientWriteOff {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("IngredientWriteOff")
            .field("write_off_id", &self.write_off_id)
            .field("transaction_id", &self.transaction_id)
            .field("storage_id", &self.storage_id)
            .field("to_storage", &self.to_storage)
            .field("ingredient_id", &self.ingredient_id)
            .field("product_id", &self.product_id)
            .field("modificator_id", &self.modificator_id)
            .field("prepack_id", &self.prepack_id)
            .field("tr_product_id", &self.tr_product_id)
            .field("weight", &self.weight)
            .field("cost", &self.cost)
            .field("cost_netto", &self.cost_netto)
            .field("user_id", &self.user_id)
            .field("type_", &self.type_)
            .field("time", &redacted(&self.time))
            .field("date", &redacted(&self.date))
            .field("unit", &self.unit)
            .field("product_name", &redacted(&self.product_name))
            .field("name", &redacted(&self.name))
            .field("reason", &redacted(&self.reason))
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_ingredient_write_off(value: &Value) -> Result<IngredientWriteOff, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("ingredient write-off is not an object"));
    };
    let Some(write_off_id) = obj.get("write_off_id").and_then(int_like) else {
        return Err(invalid("ingredient write-off missing numeric write_off_id"));
    };
    const KNOWN: &[&str] = &[
        "write_off_id",
        "transaction_id",
        "storage_id",
        "to_storage",
        "ingredient_id",
        "product_id",
        "modificator_id",
        "prepack_id",
        "tr_product_id",
        "weight",
        "cost",
        "cost_netto",
        "user_id",
        "type",
        "time",
        "date",
        "unit",
        "product_name",
        "name",
        "reason",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(IngredientWriteOff {
        write_off_id,
        transaction_id: opt_int(obj, "transaction_id")?,
        storage_id: opt_int(obj, "storage_id")?,
        to_storage: opt_int(obj, "to_storage")?,
        ingredient_id: opt_int(obj, "ingredient_id")?,
        product_id: opt_int(obj, "product_id")?,
        modificator_id: opt_int(obj, "modificator_id")?,
        prepack_id: opt_int(obj, "prepack_id")?,
        tr_product_id: opt_int(obj, "tr_product_id")?,
        weight: opt_raw_number(obj, "weight")?,
        cost: opt_raw_number(obj, "cost")?,
        cost_netto: opt_raw_number(obj, "cost_netto")?,
        user_id: opt_int(obj, "user_id")?,
        type_: opt_int(obj, "type")?,
        time: opt_str(obj, "time"),
        date: opt_str(obj, "date"),
        unit: opt_str(obj, "unit"),
        product_name: opt_str(obj, "product_name"),
        name: opt_str(obj, "name"),
        reason: opt_str(obj, "reason"),
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetWastesParams {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub id_1c: Option<bool>,
}

impl GetWastesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(date_from) = &self.date_from {
            pairs.push(("dateFrom".to_string(), date_from.clone()));
        }
        if let Some(date_to) = &self.date_to {
            pairs.push(("dateTo".to_string(), date_to.clone()));
        }
        if self.id_1c == Some(true) {
            pairs.push(("1c_id".to_string(), "true".to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct WasteSummary {
    pub waste_id: i64,
    pub total_sum: Option<RawNumber>,
    pub total_sum_netto: Option<RawNumber>,
    pub user_id: Option<i64>,
    pub storage_id: Option<i64>,
    pub date: Option<String>,
    pub reason_id: Option<i64>,
    pub reason_name: Option<String>,
    pub deleted: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for WasteSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("WasteSummary")
            .field("waste_id", &self.waste_id)
            .field("total_sum", &self.total_sum)
            .field("total_sum_netto", &self.total_sum_netto)
            .field("user_id", &self.user_id)
            .field("storage_id", &self.storage_id)
            .field("date", &redacted(&self.date))
            .field("reason_id", &self.reason_id)
            .field("reason_name", &redacted(&self.reason_name))
            .field("deleted", &self.deleted)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_waste_summary(value: &Value) -> Result<WasteSummary, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("waste summary is not an object"));
    };
    let Some(waste_id) = obj.get("waste_id").and_then(int_like) else {
        return Err(invalid("waste summary missing numeric waste_id"));
    };
    const KNOWN: &[&str] = &[
        "waste_id",
        "total_sum",
        "total_sum_netto",
        "user_id",
        "storage_id",
        "date",
        "reason_id",
        "reason_name",
        "delete",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(WasteSummary {
        waste_id,
        total_sum: opt_raw_number(obj, "total_sum")?,
        total_sum_netto: opt_raw_number(obj, "total_sum_netto")?,
        user_id: opt_int(obj, "user_id")?,
        storage_id: opt_int(obj, "storage_id")?,
        date: opt_str(obj, "date"),
        reason_id: opt_int(obj, "reason_id")?,
        reason_name: opt_str(obj, "reason_name"),
        deleted: opt_int(obj, "delete")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetWasteParams {
    pub waste_id: Option<i64>,
}

impl GetWasteParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        match self.waste_id {
            Some(waste_id) => vec![("waste_id".to_string(), waste_id.to_string())],
            None => Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct WasteElementIngredient {
    pub write_off_id: Option<i64>,
    pub ingredient_id: Option<i64>,
    pub product_id: Option<i64>,
    pub modificator_id: Option<i64>,
    pub prepack_id: Option<i64>,
    pub weight: Option<RawNumber>,
    pub unit: Option<String>,
    pub cost: Option<RawNumber>,
    pub cost_netto: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for WasteElementIngredient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("WasteElementIngredient")
            .field("write_off_id", &self.write_off_id)
            .field("ingredient_id", &self.ingredient_id)
            .field("product_id", &self.product_id)
            .field("modificator_id", &self.modificator_id)
            .field("prepack_id", &self.prepack_id)
            .field("weight", &self.weight)
            .field("unit", &self.unit)
            .field("cost", &self.cost)
            .field("cost_netto", &self.cost_netto)
            .field("extra_len", &extra_len)
            .finish()
    }
}

fn parse_waste_element_ingredient(value: &Value) -> Result<WasteElementIngredient, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("waste element ingredient is not an object"));
    };
    const KNOWN: &[&str] = &[
        "write_off_id",
        "ingredient_id",
        "product_id",
        "modificator_id",
        "prepack_id",
        "weight",
        "unit",
        "cost",
        "cost_netto",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(WasteElementIngredient {
        write_off_id: opt_int(obj, "write_off_id")?,
        ingredient_id: opt_int(obj, "ingredient_id")?,
        product_id: opt_int(obj, "product_id")?,
        modificator_id: opt_int(obj, "modificator_id")?,
        prepack_id: opt_int(obj, "prepack_id")?,
        weight: opt_raw_number(obj, "weight")?,
        unit: opt_str(obj, "unit"),
        cost: opt_raw_number(obj, "cost")?,
        cost_netto: opt_raw_number(obj, "cost_netto")?,
        extra,
    })
}

#[derive(Clone, Default, PartialEq)]
pub struct WasteElement {
    pub type_: Option<i64>,
    pub product_id: Option<i64>,
    pub modificator_id: Option<i64>,
    pub ingredient_id: Option<i64>,
    pub count: Option<RawNumber>,
    pub ingredients: Vec<WasteElementIngredient>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for WasteElement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WasteElement")
            .field("type_", &self.type_)
            .field("product_id", &self.product_id)
            .field("modificator_id", &self.modificator_id)
            .field("ingredient_id", &self.ingredient_id)
            .field("count", &self.count)
            .field("ingredients_len", &self.ingredients.len())
            .field("extra_len", &self.extra.len())
            .finish()
    }
}

fn parse_waste_element(value: &Value) -> Result<WasteElement, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("waste element is not an object"));
    };
    const KNOWN: &[&str] = &[
        "type",
        "product_id",
        "modificator_id",
        "ingredient_id",
        "count",
        "ingredients",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    let ingredients = match obj.get("ingredients") {
        None => Vec::new(),
        Some(v) if v.is_null() => Vec::new(),
        Some(Value::Array(items)) => items
            .iter()
            .map(parse_waste_element_ingredient)
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => {
            return Err(invalid(
                "waste element ingredients is present but not an array",
            ))
        }
    };
    Ok(WasteElement {
        type_: opt_int(obj, "type")?,
        product_id: opt_int(obj, "product_id")?,
        modificator_id: opt_int(obj, "modificator_id")?,
        ingredient_id: opt_int(obj, "ingredient_id")?,
        count: opt_raw_number(obj, "count")?,
        ingredients,
        extra,
    })
}

#[derive(Clone, PartialEq)]
pub struct WasteDetail {
    pub waste_id: i64,
    pub total_sum: Option<RawNumber>,
    pub total_sum_netto: Option<RawNumber>,
    pub user_id: Option<i64>,
    pub storage_id: Option<i64>,
    pub date: Option<String>,
    pub reason_id: Option<i64>,
    pub reason_name: Option<String>,
    pub elements: Vec<WasteElement>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for WasteDetail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("WasteDetail")
            .field("waste_id", &self.waste_id)
            .field("total_sum", &self.total_sum)
            .field("total_sum_netto", &self.total_sum_netto)
            .field("user_id", &self.user_id)
            .field("storage_id", &self.storage_id)
            .field("date", &redacted(&self.date))
            .field("reason_id", &self.reason_id)
            .field("reason_name", &redacted(&self.reason_name))
            .field("elements_len", &self.elements.len())
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_waste_detail(value: &Value) -> Result<WasteDetail, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("waste detail is not an object"));
    };
    let Some(waste_id) = obj.get("waste_id").and_then(int_like) else {
        return Err(invalid("waste detail missing numeric waste_id"));
    };
    const KNOWN: &[&str] = &[
        "waste_id",
        "total_sum",
        "total_sum_netto",
        "user_id",
        "storage_id",
        "date",
        "reason_id",
        "reason_name",
        "elements",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    let elements = match obj.get("elements") {
        None => Vec::new(),
        Some(v) if v.is_null() => Vec::new(),
        Some(Value::Array(items)) => items
            .iter()
            .map(parse_waste_element)
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err(invalid("waste detail elements is present but not an array")),
    };
    Ok(WasteDetail {
        waste_id,
        total_sum: opt_raw_number(obj, "total_sum")?,
        total_sum_netto: opt_raw_number(obj, "total_sum_netto")?,
        user_id: opt_int(obj, "user_id")?,
        storage_id: opt_int(obj, "storage_id")?,
        date: opt_str(obj, "date"),
        reason_id: opt_int(obj, "reason_id")?,
        reason_name: opt_str(obj, "reason_name"),
        elements,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetWasteReasonsParams {}

impl GetWasteReasonsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, PartialEq)]
pub struct WasteReason {
    pub reason_id: i64,
    pub name: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for WasteReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("WasteReason")
            .field("reason_id", &self.reason_id)
            .field("name", &self.name.as_ref().map(|_| "<redacted>"))
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_waste_reason(value: &Value) -> Result<WasteReason, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("waste reason is not an object"));
    };
    let Some(reason_id) = obj.get("reason_id").and_then(int_like) else {
        return Err(invalid("waste reason missing numeric reason_id"));
    };
    const KNOWN: &[&str] = &["reason_id", "name"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(WasteReason {
        reason_id,
        name: opt_str(obj, "name"),
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WriteOffInput {
    pub id: Option<i64>,
    pub date: Option<String>,
    pub storage_id: Option<i64>,
    pub reason_id: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl WriteOffInput {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "id", &self.id);
        put_str(&mut map, "date", &self.date);
        put_int(&mut map, "storage_id", &self.storage_id);
        put_int(&mut map, "reason_id", &self.reason_id);
        for (k, v) in &self.extra {
            map.entry(k.clone()).or_insert_with(|| v.clone());
        }
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WriteOffIngredientInput {
    pub id: Option<i64>,
    pub type_: Option<i64>,
    pub weight: Option<RawNumber>,
    pub sum: Option<RawNumber>,
    pub packing: Option<i64>,
    pub reason: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl WriteOffIngredientInput {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "id", &self.id);
        put_int(&mut map, "type", &self.type_);
        put_raw_number(&mut map, "weight", &self.weight);
        put_raw_number(&mut map, "sum", &self.sum);
        put_int(&mut map, "packing", &self.packing);
        put_str(&mut map, "reason", &self.reason);
        for (k, v) in &self.extra {
            map.entry(k.clone()).or_insert_with(|| v.clone());
        }
        Value::Object(map)
    }
}

fn write_off_body(
    write_off: &WriteOffInput,
    ingredient: &Option<Vec<WriteOffIngredientInput>>,
) -> Value {
    let mut map = Map::new();
    map.insert("write_off".to_string(), write_off.json_body());
    if let Some(items) = ingredient {
        map.insert(
            "ingredient".to_string(),
            Value::Array(items.iter().map(|i| i.json_body()).collect()),
        );
    }
    Value::Object(map)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateWriteOffParams {
    pub write_off: WriteOffInput,
    pub ingredient: Option<Vec<WriteOffIngredientInput>>,
}

impl CreateWriteOffParams {
    pub fn json_body(&self) -> Value {
        write_off_body(&self.write_off, &self.ingredient)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateWriteOffParams {
    pub write_off: WriteOffInput,
    pub ingredient: Option<Vec<WriteOffIngredientInput>>,
}

impl UpdateWriteOffParams {
    pub fn json_body(&self) -> Value {
        write_off_body(&self.write_off, &self.ingredient)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteWriteOffParams {
    pub write_off_id: i64,
}

impl DeleteWriteOffParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("write_off_id".to_string(), Value::from(self.write_off_id));
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetStoragesParams {}

impl GetStoragesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetStorageParams {
    pub storage_id: Option<i64>,
}

impl GetStorageParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        match self.storage_id {
            Some(storage_id) => vec![("storage_id".to_string(), storage_id.to_string())],
            None => Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Storage {
    pub storage_id: i64,
    pub storage_name: Option<String>,
    pub storage_adress: Option<String>,
    pub deleted: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for Storage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("Storage")
            .field("storage_id", &self.storage_id)
            .field("storage_name", &redacted(&self.storage_name))
            .field("storage_adress", &redacted(&self.storage_adress))
            .field("deleted", &self.deleted)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_storage(value: &Value) -> Result<Storage, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("storage item is not an object"));
    };
    let Some(storage_id) = obj.get("storage_id").and_then(int_like) else {
        return Err(invalid("storage missing numeric storage_id"));
    };
    const KNOWN: &[&str] = &["storage_id", "storage_name", "storage_adress", "delete"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(Storage {
        storage_id,
        storage_name: opt_str(obj, "storage_name"),
        storage_adress: opt_str(obj, "storage_adress"),
        deleted: opt_int(obj, "delete")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateStorageParams {
    pub storage_name: Option<String>,
    pub storage_adress: Option<String>,
}

impl CreateStorageParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_str(&mut map, "storage_name", &self.storage_name);
        put_str(&mut map, "storage_adress", &self.storage_adress);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateStorageParams {
    pub storage_id: Option<i64>,
    pub storage_name: Option<String>,
    pub storage_adress: Option<String>,
}

impl UpdateStorageParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "storage_id", &self.storage_id);
        put_str(&mut map, "storage_name", &self.storage_name);
        put_str(&mut map, "storage_adress", &self.storage_adress);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetPacksParams {}

impl GetPacksParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetPackParams {
    pub pack_id: Option<i64>,
}

impl GetPackParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        match self.pack_id {
            Some(pack_id) => vec![("pack_id".to_string(), pack_id.to_string())],
            None => Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Pack {
    pub pack_id: i64,
    pub name: Option<String>,
    pub unit: Option<String>,
    pub count: Option<RawNumber>,
    pub type_: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for Pack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("Pack")
            .field("pack_id", &self.pack_id)
            .field("name", &self.name.as_ref().map(|_| "<redacted>"))
            .field("unit", &self.unit)
            .field("count", &self.count)
            .field("type_", &self.type_)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_pack(value: &Value) -> Result<Pack, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("pack item is not an object"));
    };
    let Some(pack_id) = obj.get("pack_id").and_then(int_like) else {
        return Err(invalid("pack missing numeric pack_id"));
    };
    const KNOWN: &[&str] = &["pack_id", "name", "unit", "count", "type"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(Pack {
        pack_id,
        name: opt_str(obj, "name"),
        unit: opt_str(obj, "unit"),
        count: opt_raw_number(obj, "count")?,
        type_: opt_int(obj, "type")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreatePackParams {
    pub name: Option<String>,
    pub unit: Option<String>,
    pub count: Option<RawNumber>,
}

impl CreatePackParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_str(&mut map, "name", &self.name);
        put_str(&mut map, "unit", &self.unit);
        put_raw_number(&mut map, "count", &self.count);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetStorageInventoriesParams {
    pub storage_id: Option<i64>,
}

impl GetStorageInventoriesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        match self.storage_id {
            Some(storage_id) => vec![("storage_id".to_string(), storage_id.to_string())],
            None => Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct StorageInventory {
    pub inventory_id: i64,
    pub storage_id: Option<i64>,
    pub date_start: Option<String>,
    pub date_end: Option<String>,
    pub date_set: Option<String>,
    pub date_inventory: Option<String>,
    pub sum: Option<RawNumber>,
    pub sum_netto: Option<RawNumber>,
    pub inventory_status: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for StorageInventory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("StorageInventory")
            .field("inventory_id", &self.inventory_id)
            .field("storage_id", &self.storage_id)
            .field("date_start", &redacted(&self.date_start))
            .field("date_end", &redacted(&self.date_end))
            .field("date_set", &redacted(&self.date_set))
            .field("date_inventory", &redacted(&self.date_inventory))
            .field("sum", &self.sum)
            .field("sum_netto", &self.sum_netto)
            .field("inventory_status", &self.inventory_status)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_storage_inventory(value: &Value) -> Result<StorageInventory, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("storage inventory item is not an object"));
    };
    let Some(inventory_id) = obj.get("inventory_id").and_then(int_like) else {
        return Err(invalid("storage inventory missing numeric inventory_id"));
    };
    const KNOWN: &[&str] = &[
        "inventory_id",
        "storage_id",
        "date_start",
        "date_end",
        "date_set",
        "date_inventory",
        "sum",
        "sum_netto",
        "inventory_status",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(StorageInventory {
        inventory_id,
        storage_id: opt_int(obj, "storage_id")?,
        date_start: opt_str(obj, "date_start"),
        date_end: opt_str(obj, "date_end"),
        date_set: opt_str(obj, "date_set"),
        date_inventory: opt_str(obj, "date_inventory"),
        sum: opt_raw_number(obj, "sum")?,
        sum_netto: opt_raw_number(obj, "sum_netto")?,
        inventory_status: opt_int(obj, "inventory_status")?,
        extra,
    })
}

/// The contract requires exactly one of `storage_id` / `inventory_id`.
/// When both are set, `inventory_id` (the more specific selector) wins
/// and only it is sent; otherwise the single set selector is sent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetInventoryIngredientsParams {
    pub storage_id: Option<i64>,
    pub inventory_id: Option<i64>,
}

impl GetInventoryIngredientsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        if let Some(inventory_id) = self.inventory_id {
            return vec![("inventory_id".to_string(), inventory_id.to_string())];
        }
        match self.storage_id {
            Some(storage_id) => vec![("storage_id".to_string(), storage_id.to_string())],
            None => Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct InventoryIngredient {
    pub item_id: Option<i64>,
    pub item: Option<String>,
    pub startrest: Option<RawNumber>,
    pub startrestcurrency: Option<RawNumber>,
    pub startrestcurrency_netto: Option<RawNumber>,
    pub income: Option<RawNumber>,
    pub charges: Option<RawNumber>,
    pub writeoff: Option<RawNumber>,
    pub writeoffcurrency: Option<RawNumber>,
    pub writeoffcurrency_netto: Option<RawNumber>,
    pub estimatedrest: Option<RawNumber>,
    pub primecost: Option<RawNumber>,
    pub primecost_netto: Option<RawNumber>,
    pub factrest: Option<String>,
    pub fact_rest_in_prepack: Option<String>,
    pub fact_rest_sum: Option<String>,
    pub difference: Option<String>,
    pub diffcurrency: Option<String>,
    pub diffcurrency_netto: Option<String>,
    pub partial_write_off: Option<String>,
    pub unit: Option<String>,
    pub db_unit: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for InventoryIngredient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("InventoryIngredient")
            .field("item_id", &self.item_id)
            .field("item", &redacted(&self.item))
            .field("startrest", &self.startrest)
            .field("startrestcurrency", &self.startrestcurrency)
            .field("startrestcurrency_netto", &self.startrestcurrency_netto)
            .field("income", &self.income)
            .field("charges", &self.charges)
            .field("writeoff", &self.writeoff)
            .field("writeoffcurrency", &self.writeoffcurrency)
            .field("writeoffcurrency_netto", &self.writeoffcurrency_netto)
            .field("estimatedrest", &self.estimatedrest)
            .field("primecost", &self.primecost)
            .field("primecost_netto", &self.primecost_netto)
            .field("factrest", &redacted(&self.factrest))
            .field(
                "fact_rest_in_prepack",
                &redacted(&self.fact_rest_in_prepack),
            )
            .field("fact_rest_sum", &redacted(&self.fact_rest_sum))
            .field("difference", &redacted(&self.difference))
            .field("diffcurrency", &redacted(&self.diffcurrency))
            .field("diffcurrency_netto", &redacted(&self.diffcurrency_netto))
            .field("partial_write_off", &redacted(&self.partial_write_off))
            .field("unit", &self.unit)
            .field("db_unit", &self.db_unit)
            .field("extra_len", &extra_len)
            .finish()
    }
}

fn parse_inventory_ingredient(value: &Value) -> Result<InventoryIngredient, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("inventory ingredient is not an object"));
    };
    const KNOWN: &[&str] = &[
        "item_id",
        "item",
        "startrest",
        "startrestcurrency",
        "startrestcurrency_netto",
        "income",
        "charges",
        "writeoff",
        "writeoffcurrency",
        "writeoffcurrency_netto",
        "estimatedrest",
        "primecost",
        "primecost_netto",
        "factrest",
        "fact_rest_in_prepack",
        "fact_rest_sum",
        "difference",
        "diffcurrency",
        "diffcurrency_netto",
        "partial_write_off",
        "unit",
        "db_unit",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(InventoryIngredient {
        item_id: opt_int(obj, "item_id")?,
        item: opt_str(obj, "item"),
        startrest: opt_raw_number(obj, "startrest")?,
        startrestcurrency: opt_raw_number(obj, "startrestcurrency")?,
        startrestcurrency_netto: opt_raw_number(obj, "startrestcurrency_netto")?,
        income: opt_raw_number(obj, "income")?,
        charges: opt_raw_number(obj, "charges")?,
        writeoff: opt_raw_number(obj, "writeoff")?,
        writeoffcurrency: opt_raw_number(obj, "writeoffcurrency")?,
        writeoffcurrency_netto: opt_raw_number(obj, "writeoffcurrency_netto")?,
        estimatedrest: opt_raw_number(obj, "estimatedrest")?,
        primecost: opt_raw_number(obj, "primecost")?,
        primecost_netto: opt_raw_number(obj, "primecost_netto")?,
        factrest: opt_str(obj, "factrest"),
        fact_rest_in_prepack: opt_str(obj, "fact_rest_in_prepack"),
        fact_rest_sum: opt_str(obj, "fact_rest_sum"),
        difference: opt_str(obj, "difference"),
        diffcurrency: opt_str(obj, "diffcurrency"),
        diffcurrency_netto: opt_str(obj, "diffcurrency_netto"),
        partial_write_off: opt_str(obj, "partial_write_off"),
        unit: opt_str(obj, "unit"),
        db_unit: opt_str(obj, "db_unit"),
        extra,
    })
}

#[derive(Clone, PartialEq)]
pub struct InventoryPrepack {
    pub product_id: Option<i64>,
    pub product_name: Option<String>,
    pub type_: Option<i64>,
    pub weight_flag: Option<i64>,
    pub deleted: Option<i64>,
    pub factrest: Option<RawNumber>,
    pub count: Option<RawNumber>,
    pub cost: Option<RawNumber>,
    pub cost_netto: Option<RawNumber>,
    pub saved: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for InventoryPrepack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("InventoryPrepack")
            .field("product_id", &self.product_id)
            .field(
                "product_name",
                &self.product_name.as_ref().map(|_| "<redacted>"),
            )
            .field("type_", &self.type_)
            .field("weight_flag", &self.weight_flag)
            .field("deleted", &self.deleted)
            .field("factrest", &self.factrest)
            .field("count", &self.count)
            .field("cost", &self.cost)
            .field("cost_netto", &self.cost_netto)
            .field("saved", &self.saved)
            .field("extra_len", &extra_len)
            .finish()
    }
}

fn parse_inventory_prepack(value: &Value) -> Result<InventoryPrepack, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("inventory prepack is not an object"));
    };
    const KNOWN: &[&str] = &[
        "product_id",
        "product_name",
        "type",
        "weight_flag",
        "delete",
        "factrest",
        "count",
        "cost",
        "cost_netto",
        "saved",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(InventoryPrepack {
        product_id: opt_int(obj, "product_id")?,
        product_name: opt_str(obj, "product_name"),
        type_: opt_int(obj, "type")?,
        weight_flag: opt_int(obj, "weight_flag")?,
        deleted: opt_int(obj, "delete")?,
        factrest: opt_raw_number(obj, "factrest")?,
        count: opt_raw_number(obj, "count")?,
        cost: opt_raw_number(obj, "cost")?,
        cost_netto: opt_raw_number(obj, "cost_netto")?,
        saved: opt_raw_number(obj, "saved")?,
        extra,
    })
}

fn parse_keyed_or_array<T, F>(
    obj: &Map<String, Value>,
    key: &str,
    parse_item: F,
) -> Result<Vec<T>, PosterError>
where
    F: Fn(&Value) -> Result<T, PosterError>,
{
    match obj.get(key) {
        None => Ok(Vec::new()),
        Some(v) if v.is_null() => Ok(Vec::new()),
        Some(Value::Array(items)) => items.iter().map(parse_item).collect(),
        Some(Value::Object(map)) => map.values().map(parse_item).collect(),
        Some(_) => Err(PosterError::InvalidResponse {
            reason: format!("{key} is present but is neither an array nor a keyed object"),
        }),
    }
}

#[derive(Clone, PartialEq)]
pub struct InventoryIngredients {
    pub ingredients: Vec<InventoryIngredient>,
    pub manufactures: Vec<Value>,
    pub prepacks: Vec<InventoryPrepack>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for InventoryIngredients {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("InventoryIngredients")
            .field("ingredients_len", &self.ingredients.len())
            .field("manufactures_len", &self.manufactures.len())
            .field("prepacks_len", &self.prepacks.len())
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_inventory_ingredients(value: &Value) -> Result<InventoryIngredients, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("inventory ingredients response is not an object"));
    };
    const KNOWN: &[&str] = &["ingredients", "manufactures", "prepacks"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    let manufactures = match obj.get("manufactures") {
        None => Vec::new(),
        Some(v) if v.is_null() => Vec::new(),
        Some(Value::Array(items)) => items.clone(),
        Some(Value::Object(map)) => map.values().cloned().collect(),
        Some(_) => {
            return Err(invalid(
                "manufactures is present but is neither an array nor a keyed object",
            ));
        }
    };
    Ok(InventoryIngredients {
        ingredients: parse_keyed_or_array(obj, "ingredients", parse_inventory_ingredient)?,
        manufactures,
        prepacks: parse_keyed_or_array(obj, "prepacks", parse_inventory_prepack)?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetStorageLeftoversParams {
    pub storage_id: Option<i64>,
    pub type_: Option<i64>,
    pub category_id: Option<i64>,
    pub zero_leftovers: Option<bool>,
}

impl GetStorageLeftoversParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(storage_id) = self.storage_id {
            pairs.push(("storage_id".to_string(), storage_id.to_string()));
        }
        if let Some(type_) = self.type_ {
            pairs.push(("type".to_string(), type_.to_string()));
        }
        if let Some(category_id) = self.category_id {
            pairs.push(("category_id".to_string(), category_id.to_string()));
        }
        if self.zero_leftovers == Some(true) {
            pairs.push(("zero_leftovers".to_string(), "true".to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct StorageLeftoverBase {
    pub ingredient_id: i64,
    pub ingredient_name: Option<String>,
    pub ingredient_left: Option<RawNumber>,
    pub limit_value: Option<RawNumber>,
    pub ingredient_unit: Option<String>,
    pub ingredients_type: Option<i64>,
    pub storage_ingredient_sum: Option<RawNumber>,
    pub prime_cost: Option<RawNumber>,
    pub prime_cost_netto: Option<RawNumber>,
    pub hidden: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for StorageLeftoverBase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("StorageLeftoverBase")
            .field("ingredient_id", &self.ingredient_id)
            .field(
                "ingredient_name",
                &self.ingredient_name.as_ref().map(|_| "<redacted>"),
            )
            .field("ingredient_left", &self.ingredient_left)
            .field("limit_value", &self.limit_value)
            .field("ingredient_unit", &self.ingredient_unit)
            .field("ingredients_type", &self.ingredients_type)
            .field("storage_ingredient_sum", &self.storage_ingredient_sum)
            .field("prime_cost", &self.prime_cost)
            .field("prime_cost_netto", &self.prime_cost_netto)
            .field("hidden", &self.hidden)
            .field("extra_len", &extra_len)
            .finish()
    }
}

fn parse_leftover_base(obj: &Map<String, Value>) -> Result<StorageLeftoverBase, PosterError> {
    let Some(ingredient_id) = obj.get("ingredient_id").and_then(int_like) else {
        return Err(PosterError::InvalidResponse {
            reason: "storage leftover missing numeric ingredient_id".to_string(),
        });
    };
    const KNOWN: &[&str] = &[
        "ingredient_id",
        "ingredient_name",
        "ingredient_left",
        "limit_value",
        "ingredient_unit",
        "ingredients_type",
        "storage_ingredient_sum",
        "prime_cost",
        "prime_cost_netto",
        "hidden",
        "storage_ingredient_left",
        "storage_ingredient_sum_netto",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(StorageLeftoverBase {
        ingredient_id,
        ingredient_name: opt_str(obj, "ingredient_name"),
        ingredient_left: opt_raw_number(obj, "ingredient_left")?,
        limit_value: opt_raw_number(obj, "limit_value")?,
        ingredient_unit: opt_str(obj, "ingredient_unit"),
        ingredients_type: opt_int(obj, "ingredients_type")?,
        storage_ingredient_sum: opt_raw_number(obj, "storage_ingredient_sum")?,
        prime_cost: opt_raw_number(obj, "prime_cost")?,
        prime_cost_netto: opt_raw_number(obj, "prime_cost_netto")?,
        hidden: opt_int(obj, "hidden")?,
        extra,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub enum StorageLeftover {
    Global(StorageLeftoverBase),
    PerStorage {
        base: StorageLeftoverBase,
        storage_ingredient_left: Option<RawNumber>,
        storage_ingredient_sum_netto: Option<RawNumber>,
    },
}

impl StorageLeftover {
    pub fn ingredient_id(&self) -> i64 {
        match self {
            Self::Global(base) => base.ingredient_id,
            Self::PerStorage { base, .. } => base.ingredient_id,
        }
    }

    pub fn base(&self) -> &StorageLeftoverBase {
        match self {
            Self::Global(base) => base,
            Self::PerStorage { base, .. } => base,
        }
    }
}

pub fn parse_storage_leftover(value: &Value) -> Result<StorageLeftover, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "storage leftover item is not an object".to_string(),
        });
    };
    let base = parse_leftover_base(obj)?;
    let has_per_storage = ["storage_ingredient_left", "storage_ingredient_sum_netto"]
        .iter()
        .any(|key| matches!(obj.get(*key), Some(v) if !v.is_null()));
    if has_per_storage {
        Ok(StorageLeftover::PerStorage {
            base,
            storage_ingredient_left: opt_raw_number(obj, "storage_ingredient_left")?,
            storage_ingredient_sum_netto: opt_raw_number(obj, "storage_ingredient_sum_netto")?,
        })
    } else {
        Ok(StorageLeftover::Global(base))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetReportMovementParams {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub storage_id: Option<i64>,
    pub type_: Option<i64>,
}

impl GetReportMovementParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(date_from) = &self.date_from {
            pairs.push(("dateFrom".to_string(), date_from.clone()));
        }
        if let Some(date_to) = &self.date_to {
            pairs.push(("dateTo".to_string(), date_to.clone()));
        }
        if let Some(storage_id) = self.storage_id {
            pairs.push(("storage_id".to_string(), storage_id.to_string()));
        }
        if let Some(type_) = self.type_ {
            pairs.push(("type".to_string(), type_.to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct ReportMovement {
    pub ingredient_id: i64,
    pub ingredient_name: Option<String>,
    pub cost_start: Option<RawNumber>,
    pub cost_end: Option<RawNumber>,
    pub start: Option<RawNumber>,
    pub income: Option<RawNumber>,
    pub write_offs: Option<RawNumber>,
    pub end: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for ReportMovement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("ReportMovement")
            .field("ingredient_id", &self.ingredient_id)
            .field(
                "ingredient_name",
                &self.ingredient_name.as_ref().map(|_| "<redacted>"),
            )
            .field("cost_start", &self.cost_start)
            .field("cost_end", &self.cost_end)
            .field("start", &self.start)
            .field("income", &self.income)
            .field("write_offs", &self.write_offs)
            .field("end", &self.end)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_report_movement(value: &Value) -> Result<ReportMovement, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("report movement item is not an object"));
    };
    let Some(ingredient_id) = obj.get("ingredient_id").and_then(int_like) else {
        return Err(invalid("report movement missing numeric ingredient_id"));
    };
    const KNOWN: &[&str] = &[
        "ingredient_id",
        "ingredient_name",
        "cost_start",
        "cost_end",
        "start",
        "income",
        "write_offs",
        "end",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(ReportMovement {
        ingredient_id,
        ingredient_name: opt_str(obj, "ingredient_name"),
        cost_start: opt_raw_number(obj, "cost_start")?,
        cost_end: opt_raw_number(obj, "cost_end")?,
        start: opt_raw_number(obj, "start")?,
        income: opt_raw_number(obj, "income")?,
        write_offs: opt_raw_number(obj, "write_offs")?,
        end: opt_raw_number(obj, "end")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetButcheriesParams {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

impl GetButcheriesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(page) = self.page {
            pairs.push(("page".to_string(), page.to_string()));
        }
        if let Some(per_page) = self.per_page {
            pairs.push(("perPage".to_string(), per_page.to_string()));
        }
        if let Some(date_from) = &self.date_from {
            pairs.push(("dateFrom".to_string(), date_from.clone()));
        }
        if let Some(date_to) = &self.date_to {
            pairs.push(("dateTo".to_string(), date_to.clone()));
        }
        pairs
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetButcheryParams {
    pub id: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ButcheryIngredientInput {
    pub ingredient_id: Option<i64>,
    pub storage_id: Option<i64>,
    pub count: Option<RawNumber>,
    pub selfprice_percent: Option<RawNumber>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateButcheryParams {
    pub date: String,
    pub comment: Option<String>,
    pub from_ingredients: Vec<ButcheryIngredientInput>,
    pub to_ingredients: Vec<ButcheryIngredientInput>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateButcheryParams {
    pub id: i64,
    pub date: String,
    pub comment: Option<String>,
    pub from_ingredients: Vec<ButcheryIngredientInput>,
    pub to_ingredients: Vec<ButcheryIngredientInput>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteButcheryParams {
    pub id: i64,
}

#[derive(Clone, PartialEq)]
pub struct ButcheryIngredient {
    pub ingredient_id: Option<i64>,
    pub storage_id: Option<i64>,
    pub name: Option<String>,
    pub unit: Option<String>,
    pub count: Option<RawNumber>,
    pub sum: Option<RawNumber>,
    pub sum_netto: Option<RawNumber>,
    pub selfprice_percent: Option<RawNumber>,
}

impl std::fmt::Debug for ButcheryIngredient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ButcheryIngredient")
            .field("ingredient_id", &self.ingredient_id)
            .field("storage_id", &self.storage_id)
            .field("name", &self.name.as_ref().map(|_| "<redacted>"))
            .field("unit", &self.unit)
            .field("count", &self.count)
            .field("sum", &self.sum)
            .field("sum_netto", &self.sum_netto)
            .field("selfprice_percent", &self.selfprice_percent)
            .finish()
    }
}

#[derive(Clone, PartialEq)]
pub struct Butchery {
    pub id: i64,
    pub date: Option<String>,
    pub comment: Option<String>,
    pub user_id: Option<i64>,
    pub from_ingredients: Vec<ButcheryIngredient>,
    pub to_ingredients: Vec<ButcheryIngredient>,
}

impl std::fmt::Debug for Butchery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        f.debug_struct("Butchery")
            .field("id", &self.id)
            .field("date", &redacted(&self.date))
            .field("comment", &redacted(&self.comment))
            .field("user_id", &self.user_id)
            .field("from_ingredients_len", &self.from_ingredients.len())
            .field("to_ingredients_len", &self.to_ingredients.len())
            .finish()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ButcheryPagination {
    pub total: Option<i64>,
    pub per_page: Option<i64>,
    pub current_page: Option<i64>,
    pub total_pages: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ButcheriesPage {
    pub data: Vec<Butchery>,
    pub pagination: ButcheryPagination,
}

#[cfg(test)]
mod tests;
