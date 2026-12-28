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

fn opt_raw_array(obj: &Map<String, Value>, key: &str) -> Result<Option<Vec<Value>>, PosterError> {
    match obj.get(key) {
        None => Ok(None),
        Some(v) if v.is_null() => Ok(None),
        Some(Value::Array(items)) => Ok(Some(items.clone())),
        Some(_) => Err(PosterError::InvalidResponse {
            reason: format!("{key} is present but not an array"),
        }),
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetClientsParams {
    pub num: Option<i64>,
    pub offset: Option<i64>,
    pub group_id: Option<i64>,
    pub phone: Option<String>,
    pub birthday: Option<String>,
    pub client_id_only: Option<bool>,
    // Wire name is `1c`; emitted only when true.
    pub one_c: Option<bool>,
    pub order_by: Option<String>,
    pub sort: Option<String>,
    pub loyalty_type: Option<i64>,
}

impl GetClientsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(num) = self.num {
            pairs.push(("num".to_string(), num.to_string()));
        }
        if let Some(offset) = self.offset {
            pairs.push(("offset".to_string(), offset.to_string()));
        }
        if let Some(group_id) = self.group_id {
            pairs.push(("group_id".to_string(), group_id.to_string()));
        }
        if let Some(phone) = &self.phone {
            pairs.push(("phone".to_string(), phone.clone()));
        }
        if let Some(birthday) = &self.birthday {
            pairs.push(("birthday".to_string(), birthday.clone()));
        }
        if self.client_id_only == Some(true) {
            pairs.push(("client_id_only".to_string(), "true".to_string()));
        }
        if self.one_c == Some(true) {
            pairs.push(("1c".to_string(), "true".to_string()));
        }
        if let Some(order_by) = &self.order_by {
            pairs.push(("order_by".to_string(), order_by.clone()));
        }
        if let Some(sort) = &self.sort {
            pairs.push(("sort".to_string(), sort.clone()));
        }
        if let Some(loyalty_type) = self.loyalty_type {
            pairs.push(("loyalty_type".to_string(), loyalty_type.to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetClientParams {
    pub client_id: Option<i64>,
    // Wire name is `1c`; emitted only when true.
    pub one_c: Option<bool>,
}

impl GetClientParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(client_id) = self.client_id {
            pairs.push(("client_id".to_string(), client_id.to_string()));
        }
        if self.one_c == Some(true) {
            pairs.push(("1c".to_string(), "true".to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct ClientRecord {
    pub client_id: i64,
    pub firstname: Option<String>,
    pub lastname: Option<String>,
    pub patronymic: Option<String>,
    pub discount_per: Option<RawNumber>,
    pub bonus: Option<RawNumber>,
    pub total_payed_sum: Option<RawNumber>,
    pub date_activale: Option<String>,
    pub phone: Option<String>,
    pub phone_number: Option<String>,
    pub email: Option<String>,
    pub birthday: Option<String>,
    pub card_number: Option<String>,
    pub client_sex: Option<i64>,
    pub country: Option<String>,
    pub city: Option<String>,
    pub address: Option<String>,
    pub addresses: Option<Vec<Value>>,
    pub comment: Option<String>,
    pub id_1c: Option<String>,
    pub client_groups_id: Option<i64>,
    pub client_groups_name: Option<String>,
    pub loyalty_type: Option<i64>,
    pub client_groups_discount: Option<RawNumber>,
    pub birthday_bonus: Option<RawNumber>,
    // Wire key is delete: 0 not removed, 1 removed.
    pub deleted: Option<i64>,
    pub ewallet: Option<RawNumber>,
    pub accumulation_products: Option<Vec<Value>>,
    pub prize_products: Option<Vec<Value>>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for ClientRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("ClientRecord")
            .field("client_id", &self.client_id)
            .field("firstname", &redacted(&self.firstname))
            .field("lastname", &redacted(&self.lastname))
            .field("patronymic", &redacted(&self.patronymic))
            .field("discount_per", &self.discount_per)
            .field("bonus", &self.bonus)
            .field("total_payed_sum", &self.total_payed_sum)
            .field("date_activale", &self.date_activale)
            .field("phone", &redacted(&self.phone))
            .field("phone_number", &redacted(&self.phone_number))
            .field("email", &redacted(&self.email))
            .field("birthday", &self.birthday)
            .field("card_number", &redacted(&self.card_number))
            .field("client_sex", &self.client_sex)
            .field("country", &self.country)
            .field("city", &self.city)
            .field("address", &redacted(&self.address))
            .field("addresses_len", &self.addresses.as_ref().map(Vec::len))
            .field("comment", &redacted(&self.comment))
            .field("id_1c", &redacted(&self.id_1c))
            .field("client_groups_id", &self.client_groups_id)
            .field("client_groups_name", &redacted(&self.client_groups_name))
            .field("loyalty_type", &self.loyalty_type)
            .field("client_groups_discount", &self.client_groups_discount)
            .field("birthday_bonus", &self.birthday_bonus)
            .field("deleted", &self.deleted)
            .field("ewallet", &self.ewallet)
            .field(
                "accumulation_products_len",
                &self.accumulation_products.as_ref().map(Vec::len),
            )
            .field(
                "prize_products_len",
                &self.prize_products.as_ref().map(Vec::len),
            )
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_client(value: &Value) -> Result<ClientRecord, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("client item is not an object"));
    };
    let Some(client_id) = obj.get("client_id").and_then(int_like) else {
        return Err(invalid("client missing numeric client_id"));
    };
    const KNOWN: &[&str] = &[
        "client_id",
        "firstname",
        "lastname",
        "patronymic",
        "discount_per",
        "bonus",
        "total_payed_sum",
        "date_activale",
        "phone",
        "phone_number",
        "email",
        "birthday",
        "card_number",
        "client_sex",
        "country",
        "city",
        "address",
        "addresses",
        "comment",
        "id_1c",
        "client_groups_id",
        "client_groups_name",
        "loyalty_type",
        "client_groups_discount",
        "birthday_bonus",
        "delete",
        "ewallet",
        "accumulation_products",
        "prize_products",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(ClientRecord {
        client_id,
        firstname: opt_str(obj, "firstname"),
        lastname: opt_str(obj, "lastname"),
        patronymic: opt_str(obj, "patronymic"),
        discount_per: opt_raw_number(obj, "discount_per")?,
        bonus: opt_raw_number(obj, "bonus")?,
        total_payed_sum: opt_raw_number(obj, "total_payed_sum")?,
        date_activale: opt_str(obj, "date_activale"),
        phone: opt_str(obj, "phone"),
        phone_number: opt_str(obj, "phone_number"),
        email: opt_str(obj, "email"),
        birthday: opt_str(obj, "birthday"),
        card_number: opt_str(obj, "card_number"),
        client_sex: opt_int(obj, "client_sex")?,
        country: opt_str(obj, "country"),
        city: opt_str(obj, "city"),
        address: opt_str(obj, "address"),
        addresses: opt_raw_array(obj, "addresses")?,
        comment: opt_str(obj, "comment"),
        id_1c: opt_str(obj, "id_1c"),
        client_groups_id: opt_int(obj, "client_groups_id")?,
        client_groups_name: opt_str(obj, "client_groups_name"),
        loyalty_type: opt_int(obj, "loyalty_type")?,
        client_groups_discount: opt_raw_number(obj, "client_groups_discount")?,
        birthday_bonus: opt_raw_number(obj, "birthday_bonus")?,
        deleted: opt_int(obj, "delete")?,
        ewallet: opt_raw_number(obj, "ewallet")?,
        accumulation_products: opt_raw_array(obj, "accumulation_products")?,
        prize_products: opt_raw_array(obj, "prize_products")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateClientParams {
    pub client_name: Option<String>,
    pub client_groups_id_client: Option<i64>,
    pub client_sex: Option<i64>,
    pub card_number: Option<String>,
    pub discount_per: Option<i64>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub birthday: Option<String>,
    pub city: Option<String>,
    pub country: Option<String>,
    pub address: Option<String>,
    pub comment: Option<String>,
    // Minor units.
    pub bonus: Option<i64>,
    // Minor units.
    pub total_payed_sum: Option<i64>,
    pub skip_phone_validation: Option<bool>,
}

impl CreateClientParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_str(&mut map, "client_name", &self.client_name);
        put_int(
            &mut map,
            "client_groups_id_client",
            &self.client_groups_id_client,
        );
        put_int(&mut map, "client_sex", &self.client_sex);
        put_str(&mut map, "card_number", &self.card_number);
        put_int(&mut map, "discount_per", &self.discount_per);
        put_str(&mut map, "phone", &self.phone);
        put_str(&mut map, "email", &self.email);
        put_str(&mut map, "birthday", &self.birthday);
        put_str(&mut map, "city", &self.city);
        put_str(&mut map, "country", &self.country);
        put_str(&mut map, "address", &self.address);
        put_str(&mut map, "comment", &self.comment);
        put_int(&mut map, "bonus", &self.bonus);
        put_int(&mut map, "total_payed_sum", &self.total_payed_sum);
        put_bool(
            &mut map,
            "skip_phone_validation",
            &self.skip_phone_validation,
        );
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateClientsParams {
    pub clients: Vec<CreateClientParams>,
}

impl CreateClientsParams {
    pub fn json_body(&self) -> Value {
        Value::Array(self.clients.iter().map(|c| c.json_body()).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateClientParams {
    pub client_id: Option<i64>,
    pub client_name: Option<String>,
    pub client_sex: Option<i64>,
    pub client_groups_id_client: Option<i64>,
    pub card_number: Option<String>,
    pub discount_per: Option<i64>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub birthday: Option<String>,
    pub city: Option<String>,
    pub country: Option<String>,
    pub address: Option<String>,
    pub comment: Option<String>,
    // Minor units.
    pub bonus: Option<i64>,
    // Minor units.
    pub total_payed_sum: Option<i64>,
    pub skip_phone_validation: Option<bool>,
}

impl UpdateClientParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "client_id", &self.client_id);
        put_str(&mut map, "client_name", &self.client_name);
        put_int(&mut map, "client_sex", &self.client_sex);
        put_int(
            &mut map,
            "client_groups_id_client",
            &self.client_groups_id_client,
        );
        put_str(&mut map, "card_number", &self.card_number);
        put_int(&mut map, "discount_per", &self.discount_per);
        put_str(&mut map, "phone", &self.phone);
        put_str(&mut map, "email", &self.email);
        put_str(&mut map, "birthday", &self.birthday);
        put_str(&mut map, "city", &self.city);
        put_str(&mut map, "country", &self.country);
        put_str(&mut map, "address", &self.address);
        put_str(&mut map, "comment", &self.comment);
        put_int(&mut map, "bonus", &self.bonus);
        put_int(&mut map, "total_payed_sum", &self.total_payed_sum);
        put_bool(
            &mut map,
            "skip_phone_validation",
            &self.skip_phone_validation,
        );
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoveClientParams {
    pub client_id: i64,
}

impl RemoveClientParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("client_id".to_string(), Value::from(self.client_id));
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemoveClientsParams {
    // Wire key is `ids` (the docs request example); the parameter
    // table names it `client_id`, which was not verified live.
    pub ids: Vec<i64>,
}

impl RemoveClientsParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "ids".to_string(),
            Value::Array(self.ids.iter().map(|id| Value::from(*id)).collect()),
        );
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeClientBonusParams {
    pub client_id: i64,
    // Points delta in minor units; zero is rejected by the server.
    pub count: i64,
    pub block_webhook: Option<bool>,
}

impl ChangeClientBonusParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("client_id".to_string(), Value::from(self.client_id));
        map.insert("count".to_string(), Value::from(self.count));
        put_bool(&mut map, "block_webhook", &self.block_webhook);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeClientPayedSumParams {
    pub client_id: i64,
    // Purchase-sum delta in minor units; zero is rejected by the server.
    pub count: i64,
    pub block_webhook: Option<bool>,
}

impl ChangeClientPayedSumParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("client_id".to_string(), Value::from(self.client_id));
        map.insert("count".to_string(), Value::from(self.count));
        put_bool(&mut map, "block_webhook", &self.block_webhook);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Set1cClientIdEntry {
    pub client_id: i64,
    pub id_1c: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Set1cClientIdParams {
    pub entries: Vec<Set1cClientIdEntry>,
}

impl Set1cClientIdParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "id".to_string(),
            Value::Array(
                self.entries
                    .iter()
                    .map(|entry| {
                        let mut entry_map = Map::new();
                        entry_map.insert("client_id".to_string(), Value::from(entry.client_id));
                        entry_map.insert("id_1c".to_string(), Value::String(entry.id_1c.clone()));
                        Value::Object(entry_map)
                    })
                    .collect(),
            ),
        );
        Value::Object(map)
    }
}

pub fn parse_set1c_ack(envelope: &Value, operation: &'static str) -> Result<bool, PosterError> {
    match envelope.get("success").and_then(int_like) {
        Some(1) => Ok(true),
        Some(0) => Ok(false),
        _ => Err(PosterError::OutcomeUnknown { operation }),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetClientsAccumulationsParams {
    pub num: Option<i64>,
    pub offset: Option<i64>,
}

impl GetClientsAccumulationsParams {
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

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientAccumulation {
    pub accumulation_product_id: Option<i64>,
    pub tr_product_id: Option<i64>,
    pub promotion_id: Option<i64>,
    pub client_id: Option<i64>,
    pub product_id: Option<i64>,
    pub modification_id: Option<i64>,
    pub status: Option<i64>,
    pub num: Option<i64>,
    // Minor units when the wire gives an integer; kept raw otherwise.
    pub product_sum: Option<RawNumber>,
    pub prize_product_id: Option<i64>,
    pub date_add: Option<String>,
    pub date_close: Option<String>,
    pub weight_flag: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_client_accumulation(value: &Value) -> Result<ClientAccumulation, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "client accumulation item is not an object".to_string(),
        });
    };
    const KNOWN: &[&str] = &[
        "accumulation_product_id",
        "tr_product_id",
        "promotion_id",
        "client_id",
        "product_id",
        "modification_id",
        "status",
        "num",
        "product_sum",
        "prize_product_id",
        "date_add",
        "date_close",
        "weight_flag",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(ClientAccumulation {
        accumulation_product_id: opt_int(obj, "accumulation_product_id")?,
        tr_product_id: opt_int(obj, "tr_product_id")?,
        promotion_id: opt_int(obj, "promotion_id")?,
        client_id: opt_int(obj, "client_id")?,
        product_id: opt_int(obj, "product_id")?,
        modification_id: opt_int(obj, "modification_id")?,
        status: opt_int(obj, "status")?,
        num: opt_int(obj, "num")?,
        product_sum: opt_raw_number(obj, "product_sum")?,
        prize_product_id: opt_int(obj, "prize_product_id")?,
        date_add: opt_str(obj, "date_add"),
        date_close: opt_str(obj, "date_close"),
        weight_flag: opt_int(obj, "weight_flag")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetClientsPrizesParams {
    pub prize_id: Option<i64>,
}

impl GetClientsPrizesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(prize_id) = self.prize_id {
            pairs.push(("prize_id".to_string(), prize_id.to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientPrize {
    pub prize_product_id: Option<i64>,
    pub transaction_id: Option<i64>,
    pub promotion_id: Option<i64>,
    pub client_id: Option<i64>,
    pub status: Option<i64>,
    pub tr_product_id: Option<i64>,
    pub num: Option<i64>,
    pub date_accrual: Option<String>,
    pub date_issuance: Option<String>,
    pub master_id: Option<i64>,
    pub weight_flag: Option<i64>,
    pub conditions: Option<Value>,
    pub bonus_products: Option<Vec<Value>>,
    pub bonus_products_condition_type: Option<i64>,
    // Kept raw when non-integer; never coerced to a float.
    pub bonus_products_condition_value: Option<RawNumber>,
    pub type_: Option<i64>,
    pub id: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_client_prize(value: &Value) -> Result<ClientPrize, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "client prize item is not an object".to_string(),
        });
    };
    const KNOWN: &[&str] = &[
        "prize_product_id",
        "transaction_id",
        "promotion_id",
        "client_id",
        "status",
        "tr_product_id",
        "num",
        "date_accrual",
        "date_issuance",
        "master_id",
        "weight_flag",
        "conditions",
        "bonus_products",
        "bonus_products_condition_type",
        "bonus_products_condition_value",
        "type",
        "id",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(ClientPrize {
        prize_product_id: opt_int(obj, "prize_product_id")?,
        transaction_id: opt_int(obj, "transaction_id")?,
        promotion_id: opt_int(obj, "promotion_id")?,
        client_id: opt_int(obj, "client_id")?,
        status: opt_int(obj, "status")?,
        tr_product_id: opt_int(obj, "tr_product_id")?,
        num: opt_int(obj, "num")?,
        date_accrual: opt_str(obj, "date_accrual"),
        date_issuance: opt_str(obj, "date_issuance"),
        master_id: opt_int(obj, "master_id")?,
        weight_flag: opt_int(obj, "weight_flag")?,
        conditions: opt_raw_value(obj, "conditions"),
        bonus_products: opt_raw_array(obj, "bonus_products")?,
        bonus_products_condition_type: opt_int(obj, "bonus_products_condition_type")?,
        bonus_products_condition_value: opt_raw_number(obj, "bonus_products_condition_value")?,
        type_: opt_int(obj, "type")?,
        id: opt_int(obj, "id")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetFeedbacksStatsParams {}

impl GetFeedbacksStatsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FeedbacksStats {
    pub count: Option<i64>,
    // Null on the wire means no rating yet; a non-integer rating is
    // kept raw rather than coerced to a float.
    pub average_rating: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_feedbacks_stats(envelope: &Value) -> Result<FeedbacksStats, PosterError> {
    // The live wire is a bare {count, averageRating} object; tolerate a
    // `response`-wrapped object carrying the same fields.
    let payload = match envelope.get("response") {
        Some(response) if response.is_object() => response,
        Some(_) => {
            return Err(PosterError::InvalidResponse {
                reason: "feedbacks stats response is not an object".to_string(),
            });
        }
        None => envelope,
    };
    let Some(obj) = payload.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "feedbacks stats payload is not an object".to_string(),
        });
    };
    const KNOWN: &[&str] = &["count", "averageRating"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(FeedbacksStats {
        count: opt_int(obj, "count")?,
        average_rating: opt_raw_number(obj, "averageRating")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddClientsAccumulationsParams {
    pub accumulation_product_id: Option<i64>,
    pub tr_product_id: Option<i64>,
    pub promotion_id: Option<i64>,
    pub client_id: Option<i64>,
    pub product_id: Option<i64>,
    pub modification_id: Option<i64>,
    pub status: Option<i64>,
    pub num: Option<i64>,
    // Minor units.
    pub product_sum: Option<i64>,
    pub prize_product_id: Option<i64>,
    pub date_add: Option<String>,
    pub date_close: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddEWalletPaymentParams {
    pub client_id: Option<i64>,
    pub transaction_id: Option<i64>,
    // Minor units.
    pub amount: Option<i64>,
    pub type_: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddEWalletTransactionParams {
    pub client_id: Option<i64>,
    // Minor units.
    pub amount: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SendSmsParams {
    pub phone: Option<String>,
    pub message: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FeedbacksParams {
    pub transaction_id: Option<i64>,
    pub rating: Option<i64>,
    pub comment: Option<String>,
    pub date_from: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetGroupsParams;

impl GetGroupsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetGroupParams {
    pub group_id: Option<i64>,
}

impl GetGroupParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(group_id) = self.group_id {
            pairs.push(("group_id".to_string(), group_id.to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct ClientGroup {
    pub client_groups_id: i64,
    pub client_groups_name: Option<String>,
    pub client_groups_discount: Option<RawNumber>,
    pub loyalty_type: Option<i64>,
    // Minor units.
    pub birthday_bonus: Option<RawNumber>,
    pub count_groups_clients: Option<i64>,
    pub use_ewallet: Option<i64>,
    // Wire key is delete: 0 not removed, 1 removed.
    pub deleted: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for ClientGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClientGroup")
            .field("client_groups_id", &self.client_groups_id)
            .field(
                "client_groups_name",
                &self.client_groups_name.as_ref().map(|_| "<redacted>"),
            )
            .field("client_groups_discount", &self.client_groups_discount)
            .field("loyalty_type", &self.loyalty_type)
            .field("birthday_bonus", &self.birthday_bonus)
            .field("count_groups_clients", &self.count_groups_clients)
            .field("use_ewallet", &self.use_ewallet)
            .field("deleted", &self.deleted)
            .field("extra_len", &self.extra.len())
            .finish()
    }
}

pub fn parse_client_group(value: &Value) -> Result<ClientGroup, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("client group item is not an object"));
    };
    let Some(client_groups_id) = obj.get("client_groups_id").and_then(int_like) else {
        return Err(invalid("client group missing numeric client_groups_id"));
    };
    const KNOWN: &[&str] = &[
        "client_groups_id",
        "client_groups_name",
        "client_groups_discount",
        "loyalty_type",
        "birthday_bonus",
        "count_groups_clients",
        "use_ewallet",
        "delete",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(ClientGroup {
        client_groups_id,
        client_groups_name: opt_str(obj, "client_groups_name"),
        client_groups_discount: opt_raw_number(obj, "client_groups_discount")?,
        loyalty_type: opt_int(obj, "loyalty_type")?,
        birthday_bonus: opt_raw_number(obj, "birthday_bonus")?,
        count_groups_clients: opt_int(obj, "count_groups_clients")?,
        use_ewallet: opt_int(obj, "use_ewallet")?,
        deleted: opt_int(obj, "delete")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateGroupParams {
    pub client_groups_name: Option<String>,
    pub loyalty_type: Option<i64>,
    pub client_groups_discount: Option<i64>,
    // Minor units.
    pub birthday_bonus: Option<i64>,
    pub use_ewallet: Option<i64>,
}

impl CreateGroupParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_str(&mut map, "client_groups_name", &self.client_groups_name);
        put_int(&mut map, "loyalty_type", &self.loyalty_type);
        put_int(
            &mut map,
            "client_groups_discount",
            &self.client_groups_discount,
        );
        put_int(&mut map, "birthday_bonus", &self.birthday_bonus);
        put_int(&mut map, "use_ewallet", &self.use_ewallet);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateGroupParams {
    pub client_groups_id: Option<i64>,
    pub client_groups_name: Option<String>,
    pub loyalty_type: Option<i64>,
    pub client_groups_discount: Option<i64>,
    // Minor units.
    pub birthday_bonus: Option<i64>,
    pub use_ewallet: Option<i64>,
}

impl UpdateGroupParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "client_groups_id", &self.client_groups_id);
        put_str(&mut map, "client_groups_name", &self.client_groups_name);
        put_int(&mut map, "loyalty_type", &self.loyalty_type);
        put_int(
            &mut map,
            "client_groups_discount",
            &self.client_groups_discount,
        );
        put_int(&mut map, "birthday_bonus", &self.birthday_bonus);
        put_int(&mut map, "use_ewallet", &self.use_ewallet);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoveGroupParams {
    pub group_id: i64,
}

impl RemoveGroupParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("group_id".to_string(), Value::from(self.group_id));
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetPromotionsParams {
    pub promotion_id: Option<i64>,
}

impl GetPromotionsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(promotion_id) = self.promotion_id {
            pairs.push(("promotion_id".to_string(), promotion_id.to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetPromotionParams {
    pub promotion_id: Option<i64>,
}

impl GetPromotionParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(promotion_id) = self.promotion_id {
            pairs.push(("promotion_id".to_string(), promotion_id.to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovePromotionParams {
    pub promotion_id: i64,
}

impl RemovePromotionParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("promotion_id".to_string(), Value::from(self.promotion_id));
        Value::Object(map)
    }
}

fn opt_value(obj: &Map<String, Value>, key: &str) -> Option<Value> {
    obj.get(key).filter(|v| !v.is_null()).cloned()
}

#[derive(Clone, PartialEq)]
pub struct Promotion {
    pub promotion_id: Option<i64>,
    pub name: Option<String>,
    pub position: Option<i64>,
    pub accrual_bonuses: Option<i64>,
    pub date_start: Option<String>,
    pub date_end: Option<String>,
    pub auto_apply: Option<i64>,
    pub params: Option<Value>,
    pub conditions: Option<Value>,
    pub conditions_rule: Option<String>,
    pub conditions_exactly: Option<i64>,
    pub accumulation_type: Option<i64>,
    pub accumulation_checks_count: Option<i64>,
    pub week_days: Option<Value>,
    pub periods: Option<Value>,
    pub clients_type: Option<i64>,
    pub clients_groups: Option<Value>,
    pub result_type: Option<i64>,
    pub bonus_products: Option<Value>,
    pub bonus_products_pcs: Option<RawNumber>,
    pub bonus_products_g: Option<RawNumber>,
    pub bonus_products_condition_type: Option<i64>,
    pub bonus_products_condition_value: Option<RawNumber>,
    pub discount_value: Option<RawNumber>,
    pub discount_prices: Option<Value>,
    // Wire key is type.
    pub type_: Option<i64>,
    pub id: Option<i64>,
    pub pcs: Option<RawNumber>,
    pub g: Option<RawNumber>,
    // Minor units.
    pub sum: Option<RawNumber>,
    pub product_id: Option<i64>,
    pub start: Option<String>,
    pub end: Option<String>,
    // Minor units.
    pub price: Option<RawNumber>,
    pub bonus_dishes: Option<Value>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for Promotion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Promotion")
            .field("promotion_id", &self.promotion_id)
            .field("name", &self.name.as_ref().map(|_| "<redacted>"))
            .field("position", &self.position)
            .field("accrual_bonuses", &self.accrual_bonuses)
            .field("date_start", &self.date_start)
            .field("date_end", &self.date_end)
            .field("auto_apply", &self.auto_apply)
            .field("params_is_some", &self.params.is_some())
            .field("conditions_is_some", &self.conditions.is_some())
            .field("conditions_rule", &self.conditions_rule)
            .field("conditions_exactly", &self.conditions_exactly)
            .field("accumulation_type", &self.accumulation_type)
            .field("accumulation_checks_count", &self.accumulation_checks_count)
            .field("week_days_is_some", &self.week_days.is_some())
            .field("periods_is_some", &self.periods.is_some())
            .field("clients_type", &self.clients_type)
            .field("clients_groups_is_some", &self.clients_groups.is_some())
            .field("result_type", &self.result_type)
            .field("bonus_products_is_some", &self.bonus_products.is_some())
            .field("bonus_products_pcs", &self.bonus_products_pcs)
            .field("bonus_products_g", &self.bonus_products_g)
            .field(
                "bonus_products_condition_type",
                &self.bonus_products_condition_type,
            )
            .field(
                "bonus_products_condition_value",
                &self.bonus_products_condition_value,
            )
            .field("discount_value", &self.discount_value)
            .field("discount_prices_is_some", &self.discount_prices.is_some())
            .field("type_", &self.type_)
            .field("id", &self.id)
            .field("pcs", &self.pcs)
            .field("g", &self.g)
            .field("sum", &self.sum)
            .field("product_id", &self.product_id)
            .field("start", &self.start)
            .field("end", &self.end)
            .field("price", &self.price)
            .field("bonus_dishes_is_some", &self.bonus_dishes.is_some())
            .field("extra_len", &self.extra.len())
            .finish()
    }
}

pub fn parse_promotion(value: &Value) -> Result<Promotion, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "promotion item is not an object".to_string(),
        });
    };
    const KNOWN: &[&str] = &[
        "promotion_id",
        "name",
        "position",
        "accrual_bonuses",
        "date_start",
        "date_end",
        "auto_apply",
        "params",
        "conditions",
        "conditions_rule",
        "conditions_exactly",
        "accumulation_type",
        "accumulation_checks_count",
        "week_days",
        "periods",
        "clients_type",
        "clients_groups",
        "result_type",
        "bonus_products",
        "bonus_products_pcs",
        "bonus_products_g",
        "bonus_products_condition_type",
        "bonus_products_condition_value",
        "discount_value",
        "discount_prices",
        "type",
        "id",
        "pcs",
        "g",
        "sum",
        "product_id",
        "start",
        "end",
        "price",
        "bonus_dishes",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(Promotion {
        promotion_id: opt_int(obj, "promotion_id")?,
        name: opt_str(obj, "name"),
        position: opt_int(obj, "position")?,
        accrual_bonuses: opt_int(obj, "accrual_bonuses")?,
        date_start: opt_str(obj, "date_start"),
        date_end: opt_str(obj, "date_end"),
        auto_apply: opt_int(obj, "auto_apply")?,
        params: opt_value(obj, "params"),
        conditions: opt_value(obj, "conditions"),
        conditions_rule: opt_str(obj, "conditions_rule"),
        conditions_exactly: opt_int(obj, "conditions_exactly")?,
        accumulation_type: opt_int(obj, "accumulation_type")?,
        accumulation_checks_count: opt_int(obj, "accumulation_checks_count")?,
        week_days: opt_value(obj, "week_days"),
        periods: opt_value(obj, "periods"),
        clients_type: opt_int(obj, "clients_type")?,
        clients_groups: opt_value(obj, "clients_groups"),
        result_type: opt_int(obj, "result_type")?,
        bonus_products: opt_value(obj, "bonus_products"),
        bonus_products_pcs: opt_raw_number(obj, "bonus_products_pcs")?,
        bonus_products_g: opt_raw_number(obj, "bonus_products_g")?,
        bonus_products_condition_type: opt_int(obj, "bonus_products_condition_type")?,
        bonus_products_condition_value: opt_raw_number(obj, "bonus_products_condition_value")?,
        discount_value: opt_raw_number(obj, "discount_value")?,
        discount_prices: opt_value(obj, "discount_prices"),
        type_: opt_int(obj, "type")?,
        id: opt_int(obj, "id")?,
        pcs: opt_raw_number(obj, "pcs")?,
        g: opt_raw_number(obj, "g")?,
        sum: opt_raw_number(obj, "sum")?,
        product_id: opt_int(obj, "product_id")?,
        start: opt_str(obj, "start"),
        end: opt_str(obj, "end"),
        price: opt_raw_number(obj, "price")?,
        bonus_dishes: opt_value(obj, "bonus_dishes"),
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetLoyaltyRulesParams {
    pub loyalty_type: Option<i64>,
}

impl GetLoyaltyRulesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(loyalty_type) = self.loyalty_type {
            pairs.push(("loyalty_type".to_string(), loyalty_type.to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LoyaltyRule {
    pub rule_id: i64,
    pub loyalty_type: Option<i64>,
    // Minor units.
    pub value: Option<RawNumber>,
    pub group_id: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_loyalty_rule(value: &Value) -> Result<LoyaltyRule, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("loyalty rule item is not an object"));
    };
    let Some(rule_id) = obj.get("rule_id").and_then(int_like) else {
        return Err(invalid("loyalty rule missing numeric rule_id"));
    };
    const KNOWN: &[&str] = &["rule_id", "loyalty_type", "value", "group_id"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(LoyaltyRule {
        rule_id,
        loyalty_type: opt_int(obj, "loyalty_type")?,
        value: opt_raw_number(obj, "value")?,
        group_id: opt_int(obj, "group_id")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateLoyaltyRuleInput {
    pub loyalty_type: Option<i64>,
    // Minor units.
    pub value: Option<i64>,
    pub group_id: Option<i64>,
}

impl CreateLoyaltyRuleInput {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "loyalty_type", &self.loyalty_type);
        put_int(&mut map, "value", &self.value);
        put_int(&mut map, "group_id", &self.group_id);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateLoyaltyRulesParams {
    pub rules: Vec<CreateLoyaltyRuleInput>,
}

impl CreateLoyaltyRulesParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "rules".to_string(),
            Value::Array(self.rules.iter().map(|r| r.json_body()).collect()),
        );
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateLoyaltyRuleInput {
    pub rule_id: Option<i64>,
    // Minor units.
    pub value: Option<i64>,
    pub group_id: Option<i64>,
}

impl UpdateLoyaltyRuleInput {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "rule_id", &self.rule_id);
        put_int(&mut map, "value", &self.value);
        put_int(&mut map, "group_id", &self.group_id);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateLoyaltyRulesParams {
    pub rules: Vec<UpdateLoyaltyRuleInput>,
}

impl UpdateLoyaltyRulesParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "rules".to_string(),
            Value::Array(self.rules.iter().map(|r| r.json_body()).collect()),
        );
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemoveLoyaltyRulesParams {
    pub rule_ids: Vec<i64>,
}

impl RemoveLoyaltyRulesParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "rule_ids".to_string(),
            Value::Array(self.rule_ids.iter().map(|id| Value::from(*id)).collect()),
        );
        Value::Object(map)
    }
}

#[cfg(test)]
mod tests;
