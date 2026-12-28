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

fn put_raw_number(map: &mut Map<String, Value>, key: &str, value: &Option<RawNumber>) {
    if let Some(value) = value {
        map.insert(
            key.to_string(),
            match value {
                RawNumber::Integer(n) => Value::from(*n),
                RawNumber::Raw(v) => v.clone(),
            },
        );
    }
}

fn extra_fields(obj: &Map<String, Value>, known: &[&str]) -> BTreeMap<String, Value> {
    obj.iter()
        .filter(|(k, _)| !known.contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

fn parse_array<T>(
    obj: &Map<String, Value>,
    key: &str,
    parse_item: fn(&Value) -> Result<T, PosterError>,
) -> Result<Vec<T>, PosterError> {
    match obj.get(key) {
        None => Ok(Vec::new()),
        Some(v) if v.is_null() => Ok(Vec::new()),
        Some(Value::Array(items)) => items.iter().map(parse_item).collect(),
        Some(_) => Err(PosterError::InvalidResponse {
            reason: format!("{key} is present but not an array"),
        }),
    }
}

fn parse_page_info(value: &Value) -> Result<TransactionsPageInfo, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "transactions page info is not an object".to_string(),
        });
    };
    Ok(TransactionsPageInfo {
        per_page: opt_int(obj, "per_page")?,
        page: opt_int(obj, "page")?,
        count: opt_int(obj, "count")?,
        extra: extra_fields(obj, &["per_page", "page", "count"]),
    })
}

fn parse_opt_page_info(
    obj: &Map<String, Value>,
) -> Result<Option<TransactionsPageInfo>, PosterError> {
    match obj.get("page") {
        None => Ok(None),
        Some(v) if v.is_null() => Ok(None),
        Some(v) => Ok(Some(parse_page_info(v)?)),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TransactionsPageInfo {
    pub per_page: Option<i64>,
    pub page: Option<i64>,
    pub count: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetTransactionsListParams {
    pub date_from: String,
    pub date_to: String,
    pub per_page: Option<i64>,
    pub page: Option<i64>,
}

impl GetTransactionsListParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = vec![
            ("date_from".to_string(), self.date_from.clone()),
            ("date_to".to_string(), self.date_to.clone()),
        ];
        if let Some(per_page) = self.per_page {
            pairs.push(("per_page".to_string(), per_page.to_string()));
        }
        if let Some(page) = self.page {
            pairs.push(("page".to_string(), page.to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetTransactionsWriteOffsParams {
    pub date_from: String,
    pub date_to: String,
    pub per_page: Option<i64>,
    pub page: Option<i64>,
}

impl GetTransactionsWriteOffsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = vec![
            ("date_from".to_string(), self.date_from.clone()),
            ("date_to".to_string(), self.date_to.clone()),
        ];
        if let Some(per_page) = self.per_page {
            pairs.push(("per_page".to_string(), per_page.to_string()));
        }
        if let Some(page) = self.page {
            pairs.push(("page".to_string(), page.to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetTransactionDishCompositionParams {
    pub transaction_id: i64,
    pub product_id: i64,
    pub modificator_id: Option<i64>,
}

impl GetTransactionDishCompositionParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = vec![
            (
                "transaction_id".to_string(),
                self.transaction_id.to_string(),
            ),
            ("product_id".to_string(), self.product_id.to_string()),
        ];
        if let Some(modificator_id) = self.modificator_id {
            pairs.push(("modificator_id".to_string(), modificator_id.to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct TransactionProduct {
    pub product_id: Option<i64>,
    pub modification_id: Option<i64>,
    pub type_: Option<i64>,
    pub workshop_id: Option<i64>,
    pub num: Option<RawNumber>,
    pub product_sum: Option<RawNumber>,
    pub payed_sum: Option<RawNumber>,
    pub cert_sum: Option<RawNumber>,
    pub bonus_sum: Option<RawNumber>,
    pub bonus_accrual: Option<RawNumber>,
    pub round_sum: Option<RawNumber>,
    pub discount: Option<i64>,
    pub print_fiscal: Option<i64>,
    pub tax_id: Option<i64>,
    pub tax_value: Option<RawNumber>,
    pub tax_type: Option<i64>,
    pub tax_fiscal: Option<i64>,
    pub tax_sum: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for TransactionProduct {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("TransactionProduct")
            .field("product_id", &self.product_id)
            .field("modification_id", &self.modification_id)
            .field("type_", &self.type_)
            .field("workshop_id", &self.workshop_id)
            .field("num", &self.num)
            .field("product_sum", &self.product_sum)
            .field("payed_sum", &self.payed_sum)
            .field("cert_sum", &self.cert_sum)
            .field("bonus_sum", &self.bonus_sum)
            .field("bonus_accrual", &self.bonus_accrual)
            .field("round_sum", &self.round_sum)
            .field("discount", &self.discount)
            .field("print_fiscal", &self.print_fiscal)
            .field("tax_id", &self.tax_id)
            .field("tax_value", &self.tax_value)
            .field("tax_type", &self.tax_type)
            .field("tax_fiscal", &self.tax_fiscal)
            .field("tax_sum", &self.tax_sum)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_transaction_product(value: &Value) -> Result<TransactionProduct, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "transaction product is not an object".to_string(),
        });
    };
    Ok(TransactionProduct {
        product_id: opt_int(obj, "product_id")?,
        modification_id: opt_int(obj, "modification_id")?,
        type_: opt_int(obj, "type")?,
        workshop_id: opt_int(obj, "workshop_id")?,
        num: opt_raw_number(obj, "num")?,
        product_sum: opt_raw_number(obj, "product_sum")?,
        payed_sum: opt_raw_number(obj, "payed_sum")?,
        cert_sum: opt_raw_number(obj, "cert_sum")?,
        bonus_sum: opt_raw_number(obj, "bonus_sum")?,
        bonus_accrual: opt_raw_number(obj, "bonus_accrual")?,
        round_sum: opt_raw_number(obj, "round_sum")?,
        discount: opt_int(obj, "discount")?,
        print_fiscal: opt_int(obj, "print_fiscal")?,
        tax_id: opt_int(obj, "tax_id")?,
        tax_value: opt_raw_number(obj, "tax_value")?,
        tax_type: opt_int(obj, "tax_type")?,
        tax_fiscal: opt_int(obj, "tax_fiscal")?,
        tax_sum: opt_raw_number(obj, "tax_sum")?,
        extra: extra_fields(
            obj,
            &[
                "product_id",
                "modification_id",
                "type",
                "workshop_id",
                "num",
                "product_sum",
                "payed_sum",
                "cert_sum",
                "bonus_sum",
                "bonus_accrual",
                "round_sum",
                "discount",
                "print_fiscal",
                "tax_id",
                "tax_value",
                "tax_type",
                "tax_fiscal",
                "tax_sum",
            ],
        ),
    })
}

#[derive(Clone, PartialEq)]
pub struct TransactionRow {
    pub transaction_id: Option<i64>,
    pub table_id: Option<i64>,
    pub spot_id: Option<i64>,
    pub client_id: Option<i64>,
    pub sum: Option<RawNumber>,
    pub payed_sum: Option<RawNumber>,
    pub payed_cash: Option<RawNumber>,
    pub payed_card: Option<RawNumber>,
    pub payed_cert: Option<RawNumber>,
    pub payed_bonus: Option<RawNumber>,
    pub payed_third_party: Option<RawNumber>,
    pub round_sum: Option<RawNumber>,
    pub pay_type: Option<i64>,
    pub reason: Option<i64>,
    pub tip_sum: Option<RawNumber>,
    pub bonus: Option<RawNumber>,
    pub discount: Option<RawNumber>,
    pub print_fiscal: Option<i64>,
    pub date_close: Option<String>,
    pub products: Vec<TransactionProduct>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for TransactionRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("TransactionRow")
            .field("transaction_id", &self.transaction_id)
            .field("table_id", &self.table_id)
            .field("spot_id", &self.spot_id)
            .field("client_id", &self.client_id)
            .field("sum", &self.sum)
            .field("payed_sum", &self.payed_sum)
            .field("payed_cash", &self.payed_cash)
            .field("payed_card", &self.payed_card)
            .field("payed_cert", &self.payed_cert)
            .field("payed_bonus", &self.payed_bonus)
            .field("payed_third_party", &self.payed_third_party)
            .field("round_sum", &self.round_sum)
            .field("pay_type", &self.pay_type)
            .field("reason", &self.reason)
            .field("tip_sum", &self.tip_sum)
            .field("bonus", &self.bonus)
            .field("discount", &self.discount)
            .field("print_fiscal", &self.print_fiscal)
            .field("date_close", &self.date_close)
            .field("products_len", &self.products.len())
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_transaction_row(value: &Value) -> Result<TransactionRow, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "transaction row is not an object".to_string(),
        });
    };
    Ok(TransactionRow {
        transaction_id: opt_int(obj, "transaction_id")?,
        table_id: opt_int(obj, "table_id")?,
        spot_id: opt_int(obj, "spot_id")?,
        client_id: opt_int(obj, "client_id")?,
        sum: opt_raw_number(obj, "sum")?,
        payed_sum: opt_raw_number(obj, "payed_sum")?,
        payed_cash: opt_raw_number(obj, "payed_cash")?,
        payed_card: opt_raw_number(obj, "payed_card")?,
        payed_cert: opt_raw_number(obj, "payed_cert")?,
        payed_bonus: opt_raw_number(obj, "payed_bonus")?,
        payed_third_party: opt_raw_number(obj, "payed_third_party")?,
        round_sum: opt_raw_number(obj, "round_sum")?,
        pay_type: opt_int(obj, "pay_type")?,
        reason: opt_int(obj, "reason")?,
        tip_sum: opt_raw_number(obj, "tip_sum")?,
        bonus: opt_raw_number(obj, "bonus")?,
        discount: opt_raw_number(obj, "discount")?,
        print_fiscal: opt_int(obj, "print_fiscal")?,
        date_close: opt_str(obj, "date_close"),
        products: parse_array(obj, "products", parse_transaction_product)?,
        extra: extra_fields(
            obj,
            &[
                "transaction_id",
                "table_id",
                "spot_id",
                "client_id",
                "sum",
                "payed_sum",
                "payed_cash",
                "payed_card",
                "payed_cert",
                "payed_bonus",
                "payed_third_party",
                "round_sum",
                "pay_type",
                "reason",
                "tip_sum",
                "bonus",
                "discount",
                "print_fiscal",
                "date_close",
                "products",
            ],
        ),
    })
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransactionsPage {
    pub count: Option<i64>,
    pub page: Option<TransactionsPageInfo>,
    pub data: Vec<TransactionRow>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_transactions_page(value: &Value) -> Result<TransactionsPage, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "transactions response is not an object".to_string(),
        });
    };
    Ok(TransactionsPage {
        count: opt_int(obj, "count")?,
        page: parse_opt_page_info(obj)?,
        data: parse_array(obj, "data", parse_transaction_row)?,
        extra: extra_fields(obj, &["count", "page", "data"]),
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TransactionWriteOff {
    pub write_off_id: Option<i64>,
    pub storage_id: Option<i64>,
    pub product_id: Option<i64>,
    pub modificator_id: Option<i64>,
    pub ingredient_id: Option<i64>,
    pub prepack_id: Option<i64>,
    pub cost: Option<RawNumber>,
    pub cost_netto: Option<RawNumber>,
    pub weight: Option<RawNumber>,
    pub unit: Option<String>,
    pub reason: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_transaction_write_off(value: &Value) -> Result<TransactionWriteOff, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "transaction write-off is not an object".to_string(),
        });
    };
    Ok(TransactionWriteOff {
        write_off_id: opt_int(obj, "write_off_id")?,
        storage_id: opt_int(obj, "storage_id")?,
        product_id: opt_int(obj, "product_id")?,
        modificator_id: opt_int(obj, "modificator_id")?,
        ingredient_id: opt_int(obj, "ingredient_id")?,
        prepack_id: opt_int(obj, "prepack_id")?,
        cost: opt_raw_number(obj, "cost")?,
        cost_netto: opt_raw_number(obj, "cost_netto")?,
        weight: opt_raw_number(obj, "weight")?,
        unit: opt_str(obj, "unit"),
        reason: opt_str(obj, "reason"),
        extra: extra_fields(
            obj,
            &[
                "write_off_id",
                "storage_id",
                "product_id",
                "modificator_id",
                "ingredient_id",
                "prepack_id",
                "cost",
                "cost_netto",
                "weight",
                "unit",
                "reason",
            ],
        ),
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TransactionWriteOffRow {
    pub transaction_id: Option<i64>,
    pub write_offs: Vec<TransactionWriteOff>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_transaction_write_off_row(
    value: &Value,
) -> Result<TransactionWriteOffRow, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "transaction write-off row is not an object".to_string(),
        });
    };
    Ok(TransactionWriteOffRow {
        transaction_id: opt_int(obj, "transaction_id")?,
        write_offs: parse_array(obj, "write_offs", parse_transaction_write_off)?,
        extra: extra_fields(obj, &["transaction_id", "write_offs"]),
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TransactionsWriteOffsPage {
    pub count: Option<i64>,
    pub page: Option<TransactionsPageInfo>,
    pub data: Vec<TransactionWriteOffRow>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_transactions_write_offs_page(
    value: &Value,
) -> Result<TransactionsWriteOffsPage, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "transactions write-offs response is not an object".to_string(),
        });
    };
    Ok(TransactionsWriteOffsPage {
        count: opt_int(obj, "count")?,
        page: parse_opt_page_info(obj)?,
        data: parse_array(obj, "data", parse_transaction_write_off_row)?,
        extra: extra_fields(obj, &["count", "page", "data"]),
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TransactionDishIngredient {
    pub ingredient_id: Option<i64>,
    pub type_: Option<i64>,
    pub weight: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_dish_ingredient(value: &Value) -> Result<TransactionDishIngredient, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "dish ingredient is not an object".to_string(),
        });
    };
    Ok(TransactionDishIngredient {
        ingredient_id: opt_int(obj, "ingredient_id")?,
        type_: opt_int(obj, "type")?,
        weight: opt_raw_number(obj, "weight")?,
        extra: extra_fields(obj, &["ingredient_id", "type", "weight"]),
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DishComposition {
    pub transaction_id: Option<i64>,
    pub product_id: Option<i64>,
    pub modificator_id: Option<i64>,
    pub num: Option<RawNumber>,
    pub ingredients: Vec<TransactionDishIngredient>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_dish_composition(value: &Value) -> Result<DishComposition, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "dish composition is not an object".to_string(),
        });
    };
    Ok(DishComposition {
        transaction_id: opt_int(obj, "transaction_id")?,
        product_id: opt_int(obj, "product_id")?,
        modificator_id: opt_int(obj, "modificator_id")?,
        num: opt_raw_number(obj, "num")?,
        ingredients: parse_array(obj, "ingredients", parse_dish_ingredient)?,
        extra: extra_fields(
            obj,
            &[
                "transaction_id",
                "product_id",
                "modificator_id",
                "num",
                "ingredients",
            ],
        ),
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateOrderProductInput {
    pub id: i64,
    pub count: RawNumber,
    pub price: Option<RawNumber>,
    pub modificator_id: Option<i64>,
    pub modification: Option<Vec<Value>>,
    pub comment: Option<String>,
}

impl CreateOrderProductInput {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("id".to_string(), Value::from(self.id));
        map.insert(
            "count".to_string(),
            match &self.count {
                RawNumber::Integer(n) => Value::from(*n),
                RawNumber::Raw(v) => v.clone(),
            },
        );
        put_raw_number(&mut map, "price", &self.price);
        put_int(&mut map, "modificatorId", &self.modificator_id);
        if let Some(modification) = &self.modification {
            map.insert(
                "modification".to_string(),
                Value::Array(modification.clone()),
            );
        }
        put_str(&mut map, "comment", &self.comment);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateOrderParams {
    pub spot_id: i64,
    pub table_id: Option<i64>,
    pub waiter_id: Option<i64>,
    pub guests_count: Option<i64>,
    pub service_mode: Option<i64>,
    pub auto_accept: Option<bool>,
    pub client: Option<Value>,
    pub comment: Option<String>,
    pub products: Vec<CreateOrderProductInput>,
    pub delivery: Option<Value>,
    pub payments: Option<Vec<Value>>,
    pub acquirer_payments: Option<Vec<Value>>,
}

impl CreateOrderParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("spotId".to_string(), Value::from(self.spot_id));
        put_int(&mut map, "tableId", &self.table_id);
        put_int(&mut map, "waiterId", &self.waiter_id);
        put_int(&mut map, "guestsCount", &self.guests_count);
        put_int(&mut map, "serviceMode", &self.service_mode);
        put_bool(&mut map, "autoAccept", &self.auto_accept);
        put_raw_value(&mut map, "client", &self.client);
        put_str(&mut map, "comment", &self.comment);
        map.insert(
            "products".to_string(),
            Value::Array(self.products.iter().map(|p| p.json_body()).collect()),
        );
        put_raw_value(&mut map, "delivery", &self.delivery);
        if let Some(payments) = &self.payments {
            map.insert("payments".to_string(), Value::Array(payments.clone()));
        }
        if let Some(acquirer_payments) = &self.acquirer_payments {
            map.insert(
                "acquirerPayments".to_string(),
                Value::Array(acquirer_payments.clone()),
            );
        }
        Value::Object(map)
    }
}

#[derive(Clone, PartialEq)]
pub struct CreatedOrderProduct {
    pub id: Option<i64>,
    pub count: Option<RawNumber>,
    pub price: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for CreatedOrderProduct {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("CreatedOrderProduct")
            .field("id", &self.id)
            .field("count", &self.count)
            .field("price", &self.price)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_created_order_product(value: &Value) -> Result<CreatedOrderProduct, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "created order product is not an object".to_string(),
        });
    };
    Ok(CreatedOrderProduct {
        id: opt_int(obj, "id")?,
        count: opt_raw_number(obj, "count")?,
        price: opt_raw_number(obj, "price")?,
        extra: extra_fields(obj, &["id", "count", "price"]),
    })
}

#[derive(Clone, PartialEq)]
pub struct CreatedOrder {
    pub id: Option<i64>,
    pub status: Option<i64>,
    pub pay_type: Option<i64>,
    pub sum: Option<RawNumber>,
    pub spot_id: Option<i64>,
    pub table_id: Option<i64>,
    pub waiter_id: Option<i64>,
    pub guests_count: Option<i64>,
    pub service_mode: Option<i64>,
    pub client: Option<Value>,
    pub comment: Option<String>,
    pub products: Vec<CreatedOrderProduct>,
    pub delivery: Option<Value>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for CreatedOrder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("CreatedOrder")
            .field("id", &self.id)
            .field("status", &self.status)
            .field("pay_type", &self.pay_type)
            .field("sum", &self.sum)
            .field("spot_id", &self.spot_id)
            .field("table_id", &self.table_id)
            .field("waiter_id", &self.waiter_id)
            .field("guests_count", &self.guests_count)
            .field("service_mode", &self.service_mode)
            .field("client", &self.client.as_ref().map(|_| "<redacted>"))
            .field("comment", &self.comment.as_ref().map(|_| "<redacted>"))
            .field("products_len", &self.products.len())
            .field("delivery", &self.delivery.as_ref().map(|_| "<redacted>"))
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_created_order(value: &Value) -> Result<CreatedOrder, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(PosterError::InvalidResponse {
            reason: "created order is not an object".to_string(),
        });
    };
    let Some(id) = obj.get("id").and_then(int_like) else {
        return Err(PosterError::InvalidResponse {
            reason: "created order missing numeric id".to_string(),
        });
    };
    Ok(CreatedOrder {
        id: Some(id),
        status: opt_int(obj, "status")?,
        pay_type: opt_int(obj, "payType")?,
        sum: opt_raw_number(obj, "sum")?,
        spot_id: opt_int(obj, "spotId")?,
        table_id: opt_int(obj, "tableId")?,
        waiter_id: opt_int(obj, "waiterId")?,
        guests_count: opt_int(obj, "guestsCount")?,
        service_mode: opt_int(obj, "serviceMode")?,
        client: opt_raw_value(obj, "client"),
        comment: opt_str(obj, "comment"),
        products: parse_array(obj, "products", parse_created_order_product)?,
        delivery: opt_raw_value(obj, "delivery"),
        extra: extra_fields(
            obj,
            &[
                "id",
                "status",
                "payType",
                "sum",
                "spotId",
                "tableId",
                "waiterId",
                "guestsCount",
                "serviceMode",
                "client",
                "comment",
                "products",
                "delivery",
            ],
        ),
    })
}

pub fn parse_created_order_ack(
    envelope: &Value,
    operation: &'static str,
) -> Result<CreatedOrder, PosterError> {
    let Some(response) = envelope.get("response") else {
        return Err(PosterError::OutcomeUnknown { operation });
    };
    parse_created_order(response).map_err(|_| PosterError::OutcomeUnknown { operation })
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateTransactionParams {
    pub spot_id: i64,
    pub spot_tablet_id: i64,
    pub table_id: Option<i64>,
    pub user_id: i64,
    pub guests_count: Option<i64>,
    pub service_mode: Option<i64>,
    pub time: Option<String>,
}

impl CreateTransactionParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("spot_id".to_string(), Value::from(self.spot_id));
        map.insert(
            "spot_tablet_id".to_string(),
            Value::from(self.spot_tablet_id),
        );
        put_int(&mut map, "table_id", &self.table_id);
        map.insert("user_id".to_string(), Value::from(self.user_id));
        put_int(&mut map, "guests_count", &self.guests_count);
        put_int(&mut map, "service_mode", &self.service_mode);
        put_str(&mut map, "time", &self.time);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreatedTransaction {
    pub transaction_id: i64,
    pub transaction_tablet_id: String,
}

pub fn parse_created_transaction_ack(
    envelope: &Value,
    operation: &'static str,
) -> Result<CreatedTransaction, PosterError> {
    let unknown = || PosterError::OutcomeUnknown { operation };
    let Some(response) = envelope.get("response").and_then(Value::as_object) else {
        return Err(unknown());
    };
    let Some(transaction_id) = response.get("transaction_id").and_then(int_like) else {
        return Err(unknown());
    };
    let Some(transaction_tablet_id) = response.get("transaction_tablet_id").and_then(str_like)
    else {
        return Err(unknown());
    };
    Ok(CreatedTransaction {
        transaction_id,
        transaction_tablet_id,
    })
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddTransactionProductParams {
    pub spot_id: i64,
    pub spot_tablet_id: i64,
    pub transaction_id: i64,
    pub product_id: i64,
    pub modificator_id: Option<i64>,
    pub modification: Option<String>,
    pub price: Option<RawNumber>,
    pub time: Option<String>,
    pub guest_number: Option<i64>,
}

impl AddTransactionProductParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("spot_id".to_string(), Value::from(self.spot_id));
        map.insert(
            "spot_tablet_id".to_string(),
            Value::from(self.spot_tablet_id),
        );
        map.insert(
            "transaction_id".to_string(),
            Value::from(self.transaction_id),
        );
        map.insert("product_id".to_string(), Value::from(self.product_id));
        put_int(&mut map, "modificator_id", &self.modificator_id);
        put_str(&mut map, "modification", &self.modification);
        put_raw_number(&mut map, "price", &self.price);
        put_str(&mut map, "time", &self.time);
        put_int(&mut map, "guest_number", &self.guest_number);
        Value::Object(map)
    }
}

pub fn parse_added_transaction_product_ack(
    envelope: &Value,
    operation: &'static str,
) -> Result<i64, PosterError> {
    envelope
        .get("response")
        .and_then(|r| r.get("transaction_product"))
        .and_then(int_like)
        .ok_or(PosterError::OutcomeUnknown { operation })
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChangeTransactionProductCountParams {
    pub spot_id: i64,
    pub spot_tablet_id: i64,
    pub transaction_id: i64,
    pub product_id: i64,
    pub modificator_id: Option<i64>,
    pub modification: Option<String>,
    pub count: RawNumber,
    pub time: Option<String>,
    pub guest_number: Option<i64>,
}

impl ChangeTransactionProductCountParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("spot_id".to_string(), Value::from(self.spot_id));
        map.insert(
            "spot_tablet_id".to_string(),
            Value::from(self.spot_tablet_id),
        );
        map.insert(
            "transaction_id".to_string(),
            Value::from(self.transaction_id),
        );
        map.insert("product_id".to_string(), Value::from(self.product_id));
        put_int(&mut map, "modificator_id", &self.modificator_id);
        put_str(&mut map, "modification", &self.modification);
        map.insert(
            "count".to_string(),
            match &self.count {
                RawNumber::Integer(n) => Value::from(*n),
                RawNumber::Raw(v) => v.clone(),
            },
        );
        put_str(&mut map, "time", &self.time);
        put_int(&mut map, "guest_number", &self.guest_number);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemoveTransactionProductParams {
    pub spot_id: i64,
    pub spot_tablet_id: i64,
    pub transaction_id: i64,
    pub product_id: i64,
    pub modificator_id: Option<i64>,
    pub modification: Option<String>,
    pub time: Option<String>,
}

impl RemoveTransactionProductParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("spot_id".to_string(), Value::from(self.spot_id));
        map.insert(
            "spot_tablet_id".to_string(),
            Value::from(self.spot_tablet_id),
        );
        map.insert(
            "transaction_id".to_string(),
            Value::from(self.transaction_id),
        );
        map.insert("product_id".to_string(), Value::from(self.product_id));
        put_int(&mut map, "modificator_id", &self.modificator_id);
        put_str(&mut map, "modification", &self.modification);
        put_str(&mut map, "time", &self.time);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangeClientParams {
    pub spot_id: i64,
    pub spot_tablet_id: i64,
    pub transaction_id: i64,
    pub client_id: i64,
    pub time: Option<String>,
}

impl ChangeClientParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("spot_id".to_string(), Value::from(self.spot_id));
        map.insert(
            "spot_tablet_id".to_string(),
            Value::from(self.spot_tablet_id),
        );
        map.insert(
            "transaction_id".to_string(),
            Value::from(self.transaction_id),
        );
        map.insert("client_id".to_string(), Value::from(self.client_id));
        put_str(&mut map, "time", &self.time);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangeCommentParams {
    pub spot_id: i64,
    pub spot_tablet_id: i64,
    pub transaction_id: i64,
    pub comment: String,
    pub time: Option<String>,
}

impl ChangeCommentParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("spot_id".to_string(), Value::from(self.spot_id));
        map.insert(
            "spot_tablet_id".to_string(),
            Value::from(self.spot_tablet_id),
        );
        map.insert(
            "transaction_id".to_string(),
            Value::from(self.transaction_id),
        );
        map.insert("comment".to_string(), Value::String(self.comment.clone()));
        put_str(&mut map, "time", &self.time);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChangeFiscalStatusProductInput {
    pub product_id: i64,
    pub promotion_id: Option<i64>,
    pub modification_id: Option<i64>,
    pub count: RawNumber,
}

impl ChangeFiscalStatusProductInput {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("product_id".to_string(), Value::from(self.product_id));
        put_int(&mut map, "promotion_id", &self.promotion_id);
        put_int(&mut map, "modification_id", &self.modification_id);
        map.insert(
            "count".to_string(),
            match &self.count {
                RawNumber::Integer(n) => Value::from(*n),
                RawNumber::Raw(v) => v.clone(),
            },
        );
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChangeFiscalStatusParams {
    pub transaction_id: i64,
    pub fiscal_return: Option<bool>,
    pub time: Option<String>,
    pub products: Vec<ChangeFiscalStatusProductInput>,
}

impl ChangeFiscalStatusParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "transaction_id".to_string(),
            Value::from(self.transaction_id),
        );
        put_bool(&mut map, "fiscal_return", &self.fiscal_return);
        put_str(&mut map, "time", &self.time);
        map.insert(
            "products".to_string(),
            Value::Array(self.products.iter().map(|p| p.json_body()).collect()),
        );
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CloseTransactionParams {
    pub spot_id: i64,
    pub spot_tablet_id: i64,
    pub transaction_id: i64,
    pub payed_cash: Option<RawNumber>,
    pub payed_card: Option<RawNumber>,
    pub payed_cert: Option<RawNumber>,
    pub tip_included: Option<i64>,
    pub tip_sum: Option<RawNumber>,
    pub reason: Option<i64>,
    pub print_fiscal: Option<i64>,
    pub time: Option<String>,
    pub payment_method_id: Option<i64>,
    pub acquirer_payments: Option<Vec<Value>>,
}

impl CloseTransactionParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("spot_id".to_string(), Value::from(self.spot_id));
        map.insert(
            "spot_tablet_id".to_string(),
            Value::from(self.spot_tablet_id),
        );
        map.insert(
            "transaction_id".to_string(),
            Value::from(self.transaction_id),
        );
        put_raw_number(&mut map, "payed_cash", &self.payed_cash);
        put_raw_number(&mut map, "payed_card", &self.payed_card);
        put_raw_number(&mut map, "payed_cert", &self.payed_cert);
        put_int(&mut map, "tip_included", &self.tip_included);
        put_raw_number(&mut map, "tip_sum", &self.tip_sum);
        put_int(&mut map, "reason", &self.reason);
        put_int(&mut map, "print_fiscal", &self.print_fiscal);
        put_str(&mut map, "time", &self.time);
        put_int(&mut map, "payment_method_id", &self.payment_method_id);
        if let Some(acquirer_payments) = &self.acquirer_payments {
            map.insert(
                "acquirer_payments".to_string(),
                Value::Array(acquirer_payments.clone()),
            );
        }
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemoveTransactionParams {
    pub spot_tablet_id: i64,
    pub transaction_id: i64,
    pub user_id: Option<i64>,
    pub time: Option<String>,
}

impl RemoveTransactionParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "spot_tablet_id".to_string(),
            Value::from(self.spot_tablet_id),
        );
        map.insert(
            "transaction_id".to_string(),
            Value::from(self.transaction_id),
        );
        put_int(&mut map, "user_id", &self.user_id);
        put_str(&mut map, "time", &self.time);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateTransactionParams {
    pub spot_id: i64,
    pub spot_tablet_id: i64,
    pub transaction_id: i64,
    pub courier_id: Option<i64>,
    pub processing_status: Option<i64>,
    pub comment: Option<String>,
    pub delivery_price: Option<RawNumber>,
}

impl UpdateTransactionParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("spot_id".to_string(), Value::from(self.spot_id));
        map.insert(
            "spot_tablet_id".to_string(),
            Value::from(self.spot_tablet_id),
        );
        map.insert(
            "transaction_id".to_string(),
            Value::from(self.transaction_id),
        );
        put_int(&mut map, "courier_id", &self.courier_id);
        put_int(&mut map, "processing_status", &self.processing_status);
        put_str(&mut map, "comment", &self.comment);
        put_raw_number(&mut map, "delivery_price", &self.delivery_price);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangeProductCommentParams {
    pub spot_id: i64,
    pub spot_tablet_id: i64,
    pub transaction_id: i64,
    pub product_id: i64,
    pub modificator_id: Option<i64>,
    pub modification: Option<String>,
    pub comment: String,
    pub time: Option<String>,
    pub guest_number: Option<i64>,
}

impl ChangeProductCommentParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("spot_id".to_string(), Value::from(self.spot_id));
        map.insert(
            "spot_tablet_id".to_string(),
            Value::from(self.spot_tablet_id),
        );
        map.insert(
            "transaction_id".to_string(),
            Value::from(self.transaction_id),
        );
        map.insert("product_id".to_string(), Value::from(self.product_id));
        put_int(&mut map, "modificator_id", &self.modificator_id);
        put_str(&mut map, "modification", &self.modification);
        map.insert("comment".to_string(), Value::String(self.comment.clone()));
        put_str(&mut map, "time", &self.time);
        put_int(&mut map, "guest_number", &self.guest_number);
        Value::Object(map)
    }
}

pub fn parse_err_code_ack(
    envelope: &Value,
    operation: &'static str,
    field: &str,
) -> Result<bool, PosterError> {
    match envelope
        .get("response")
        .and_then(|r| r.get(field))
        .and_then(int_like)
    {
        Some(0) => Ok(true),
        _ => Err(PosterError::OutcomeUnknown { operation }),
    }
}

#[cfg(test)]
mod tests;
