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

fn push_opt_str(pairs: &mut Vec<(String, String)>, name: &str, value: &Option<String>) {
    if let Some(value) = value {
        pairs.push((name.to_string(), value.clone()));
    }
}

fn push_opt_int(pairs: &mut Vec<(String, String)>, name: &str, value: &Option<i64>) {
    if let Some(value) = value {
        pairs.push((name.to_string(), value.to_string()));
    }
}

fn push_opt_bool(pairs: &mut Vec<(String, String)>, name: &str, value: &Option<bool>) {
    if let Some(value) = value {
        pairs.push((name.to_string(), value.to_string()));
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetDashTransactionParams {
    pub transaction_id: String,
    pub include_products: Option<bool>,
    pub include_history: Option<bool>,
    pub include_delivery: Option<bool>,
    pub timezone: Option<String>,
    pub type_: Option<String>,
    pub id: Option<i64>,
    pub status: Option<i64>,
}

impl GetDashTransactionParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = vec![("transaction_id".to_string(), self.transaction_id.clone())];
        push_opt_bool(&mut pairs, "include_products", &self.include_products);
        push_opt_bool(&mut pairs, "include_history", &self.include_history);
        push_opt_bool(&mut pairs, "include_delivery", &self.include_delivery);
        push_opt_str(&mut pairs, "timezone", &self.timezone);
        push_opt_str(&mut pairs, "type", &self.type_);
        push_opt_int(&mut pairs, "id", &self.id);
        push_opt_int(&mut pairs, "status", &self.status);
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetDashTransactionsParams {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub type_: Option<String>,
    pub id: Option<i64>,
    pub status: Option<i64>,
    pub include_products: Option<bool>,
    pub include_history: Option<bool>,
    pub include_delivery: Option<bool>,
    pub service_mode: Option<String>,
    pub courier_id: Option<i64>,
    pub next_tr: Option<String>,
    pub after_date_close: Option<String>,
    pub before_date_close: Option<String>,
    pub timezone: Option<String>,
    pub table_id: Option<i64>,
}

impl GetDashTransactionsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        push_opt_str(&mut pairs, "dateFrom", &self.date_from);
        push_opt_str(&mut pairs, "dateTo", &self.date_to);
        push_opt_str(&mut pairs, "type", &self.type_);
        push_opt_int(&mut pairs, "id", &self.id);
        push_opt_int(&mut pairs, "status", &self.status);
        push_opt_bool(&mut pairs, "include_products", &self.include_products);
        push_opt_bool(&mut pairs, "include_history", &self.include_history);
        push_opt_bool(&mut pairs, "include_delivery", &self.include_delivery);
        push_opt_str(&mut pairs, "service_mode", &self.service_mode);
        push_opt_int(&mut pairs, "courier_id", &self.courier_id);
        push_opt_str(&mut pairs, "next_tr", &self.next_tr);
        push_opt_str(&mut pairs, "after_date_close", &self.after_date_close);
        push_opt_str(&mut pairs, "before_date_close", &self.before_date_close);
        push_opt_str(&mut pairs, "timezone", &self.timezone);
        push_opt_int(&mut pairs, "table_id", &self.table_id);
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetDashTransactionProductsParams {
    pub transaction_id: String,
}

impl GetDashTransactionProductsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        vec![("transaction_id".to_string(), self.transaction_id.clone())]
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetDashTransactionsProductsParams {
    pub transactions_id: String,
}

impl GetDashTransactionsProductsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        vec![("transactions_id".to_string(), self.transactions_id.clone())]
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetDashTransactionHistoryParams {
    pub transaction_id: String,
}

impl GetDashTransactionHistoryParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        vec![("transaction_id".to_string(), self.transaction_id.clone())]
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetDashTransactionWriteoffsParams {
    pub transaction_id: String,
}

impl GetDashTransactionWriteoffsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        vec![("transaction_id".to_string(), self.transaction_id.clone())]
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetDashAnalyticsParams {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub interpolate: Option<String>,
    pub select: Option<String>,
    pub type_: Option<String>,
    pub id: Option<String>,
    pub business_day: Option<bool>,
}

impl GetDashAnalyticsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        push_opt_str(&mut pairs, "dateFrom", &self.date_from);
        push_opt_str(&mut pairs, "dateTo", &self.date_to);
        push_opt_str(&mut pairs, "interpolate", &self.interpolate);
        push_opt_str(&mut pairs, "select", &self.select);
        push_opt_str(&mut pairs, "type", &self.type_);
        push_opt_str(&mut pairs, "id", &self.id);
        push_opt_bool(&mut pairs, "business_day", &self.business_day);
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetDashProductsSalesParams {
    pub spot_id: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

impl GetDashProductsSalesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        push_opt_int(&mut pairs, "spot_id", &self.spot_id);
        push_opt_str(&mut pairs, "date_from", &self.date_from);
        push_opt_str(&mut pairs, "date_to", &self.date_to);
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetDashCategoriesSalesParams {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub spot_id: Option<i64>,
}

impl GetDashCategoriesSalesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        push_opt_str(&mut pairs, "dateFrom", &self.date_from);
        push_opt_str(&mut pairs, "dateTo", &self.date_to);
        push_opt_int(&mut pairs, "spot_id", &self.spot_id);
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetDashClientsSalesParams {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

impl GetDashClientsSalesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        push_opt_str(&mut pairs, "dateFrom", &self.date_from);
        push_opt_str(&mut pairs, "dateTo", &self.date_to);
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetDashWaitersSalesParams {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

impl GetDashWaitersSalesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        push_opt_str(&mut pairs, "dateFrom", &self.date_from);
        push_opt_str(&mut pairs, "dateTo", &self.date_to);
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetDashSpotsSalesParams {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub spot_id: Option<i64>,
}

impl GetDashSpotsSalesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        push_opt_str(&mut pairs, "dateFrom", &self.date_from);
        push_opt_str(&mut pairs, "dateTo", &self.date_to);
        push_opt_int(&mut pairs, "spot_id", &self.spot_id);
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetDashPaymentsReportParams {
    pub spot_id: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

impl GetDashPaymentsReportParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        push_opt_str(&mut pairs, "spot_id", &self.spot_id);
        push_opt_str(&mut pairs, "date_from", &self.date_from);
        push_opt_str(&mut pairs, "date_to", &self.date_to);
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct DashTransaction {
    pub transaction_id: String,
    pub date_start: Option<String>,
    pub date_start_new: Option<String>,
    pub date_close: Option<String>,
    pub status: Option<String>,
    pub guests_count: Option<String>,
    pub name: Option<String>,
    pub discount: Option<String>,
    pub bonus: Option<String>,
    pub pay_type: Option<String>,
    pub payed_bonus: Option<RawNumber>,
    pub payed_card: Option<RawNumber>,
    pub payed_cash: Option<RawNumber>,
    pub payed_sum: Option<RawNumber>,
    pub payed_third_party: Option<RawNumber>,
    pub round_sum: Option<RawNumber>,
    pub tip_sum: Option<RawNumber>,
    pub tips_card: Option<RawNumber>,
    pub tips_cash: Option<RawNumber>,
    pub sum: Option<RawNumber>,
    pub spot_id: Option<String>,
    pub table_id: Option<String>,
    pub user_id: Option<String>,
    pub client_id: Option<String>,
    pub transaction_comment: Option<String>,
    pub reason: Option<String>,
    pub print_fiscal: Option<String>,
    pub total_profit: Option<RawNumber>,
    pub total_profit_netto: Option<RawNumber>,
    pub table_name: Option<String>,
    pub client_firstname: Option<String>,
    pub client_lastname: Option<String>,
    pub service_mode: Option<String>,
    pub processing_status: Option<String>,
    pub client_phone: Option<String>,
    pub delivery: Option<Value>,
    pub products: Option<Value>,
    pub history: Option<Value>,
    pub payment_method_id: Option<String>,
    pub bill_amount: Option<RawNumber>,
    pub delivery_price: Option<RawNumber>,
    pub country: Option<String>,
    pub comment: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for DashTransaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        f.debug_struct("DashTransaction")
            .field("transaction_id", &self.transaction_id)
            .field("date_start", &self.date_start)
            .field("date_start_new", &self.date_start_new)
            .field("date_close", &self.date_close)
            .field("status", &self.status)
            .field("guests_count", &self.guests_count)
            .field("name", &self.name)
            .field("discount", &self.discount)
            .field("bonus", &self.bonus)
            .field("pay_type", &self.pay_type)
            .field("payed_bonus", &self.payed_bonus)
            .field("payed_card", &self.payed_card)
            .field("payed_cash", &self.payed_cash)
            .field("payed_sum", &self.payed_sum)
            .field("payed_third_party", &self.payed_third_party)
            .field("round_sum", &self.round_sum)
            .field("tip_sum", &self.tip_sum)
            .field("tips_card", &self.tips_card)
            .field("tips_cash", &self.tips_cash)
            .field("sum", &self.sum)
            .field("spot_id", &self.spot_id)
            .field("table_id", &self.table_id)
            .field("user_id", &self.user_id)
            .field("client_id", &self.client_id)
            .field("transaction_comment", &redacted(&self.transaction_comment))
            .field("reason", &self.reason)
            .field("print_fiscal", &self.print_fiscal)
            .field("total_profit", &self.total_profit)
            .field("total_profit_netto", &self.total_profit_netto)
            .field("table_name", &self.table_name)
            .field("client_firstname", &redacted(&self.client_firstname))
            .field("client_lastname", &redacted(&self.client_lastname))
            .field("service_mode", &self.service_mode)
            .field("processing_status", &self.processing_status)
            .field("client_phone", &redacted(&self.client_phone))
            .field("delivery_present", &self.delivery.is_some())
            .field("products_present", &self.products.is_some())
            .field("history_present", &self.history.is_some())
            .field("payment_method_id", &self.payment_method_id)
            .field("bill_amount", &self.bill_amount)
            .field("delivery_price", &self.delivery_price)
            .field("country", &self.country)
            .field("comment", &redacted(&self.comment))
            .field("extra_len", &extra_len)
            .finish()
    }
}

const TRANSACTION_KNOWN: &[&str] = &[
    "transaction_id",
    "date_start",
    "date_start_new",
    "date_close",
    "status",
    "guests_count",
    "name",
    "discount",
    "bonus",
    "pay_type",
    "payed_bonus",
    "payed_card",
    "payed_cash",
    "payed_sum",
    "payed_third_party",
    "round_sum",
    "tip_sum",
    "tips_card",
    "tips_cash",
    "sum",
    "spot_id",
    "table_id",
    "user_id",
    "client_id",
    "transaction_comment",
    "reason",
    "print_fiscal",
    "total_profit",
    "total_profit_netto",
    "table_name",
    "client_firstname",
    "client_lastname",
    "service_mode",
    "processing_status",
    "client_phone",
    "delivery",
    "products",
    "history",
    "payment_method_id",
    "delivery_zone_id",
    "bill_amount",
    "delivery_price",
    "country",
    "city",
    "address1",
    "address2",
    "comment",
    "lat",
    "lng",
    "zip_code",
    "delivery_time",
    "courier_id",
    "product_id",
    "modification_id",
    "product_price",
    "num",
    "product_cost",
    "product_cost_netto",
    "product_profit",
    "product_profit_netto",
    "tax_id",
    "tax_value",
    "tax_type",
    "tax_fiscal",
    "tax_sum",
    "payed_cert",
    "payed_card_type",
    "payed_ewallet",
];

pub fn parse_dash_transaction(value: &Value) -> Result<DashTransaction, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("dash transaction is not an object"));
    };
    let Some(transaction_id) =
        obj.get("transaction_id")
            .and_then(|v| if v.is_null() { None } else { str_like(v) })
    else {
        return Err(invalid("dash transaction missing transaction_id"));
    };
    Ok(DashTransaction {
        transaction_id,
        date_start: opt_str(obj, "date_start"),
        date_start_new: opt_str(obj, "date_start_new"),
        date_close: opt_str(obj, "date_close"),
        status: opt_str(obj, "status"),
        guests_count: opt_str(obj, "guests_count"),
        name: opt_str(obj, "name"),
        discount: opt_str(obj, "discount"),
        bonus: opt_str(obj, "bonus"),
        pay_type: opt_str(obj, "pay_type"),
        payed_bonus: opt_raw_number(obj, "payed_bonus")?,
        payed_card: opt_raw_number(obj, "payed_card")?,
        payed_cash: opt_raw_number(obj, "payed_cash")?,
        payed_sum: opt_raw_number(obj, "payed_sum")?,
        payed_third_party: opt_raw_number(obj, "payed_third_party")?,
        round_sum: opt_raw_number(obj, "round_sum")?,
        tip_sum: opt_raw_number(obj, "tip_sum")?,
        tips_card: opt_raw_number(obj, "tips_card")?,
        tips_cash: opt_raw_number(obj, "tips_cash")?,
        sum: opt_raw_number(obj, "sum")?,
        spot_id: opt_str(obj, "spot_id"),
        table_id: opt_str(obj, "table_id"),
        user_id: opt_str(obj, "user_id"),
        client_id: opt_str(obj, "client_id"),
        transaction_comment: opt_str(obj, "transaction_comment"),
        reason: opt_str(obj, "reason"),
        print_fiscal: opt_str(obj, "print_fiscal"),
        total_profit: opt_raw_number(obj, "total_profit")?,
        total_profit_netto: opt_raw_number(obj, "total_profit_netto")?,
        table_name: opt_str(obj, "table_name"),
        client_firstname: opt_str(obj, "client_firstname"),
        client_lastname: opt_str(obj, "client_lastname"),
        service_mode: opt_str(obj, "service_mode"),
        processing_status: opt_str(obj, "processing_status"),
        client_phone: opt_str(obj, "client_phone"),
        delivery: opt_value(obj, "delivery"),
        products: opt_value(obj, "products"),
        history: opt_value(obj, "history"),
        payment_method_id: opt_str(obj, "payment_method_id"),
        bill_amount: opt_raw_number(obj, "bill_amount")?,
        delivery_price: opt_raw_number(obj, "delivery_price")?,
        country: opt_str(obj, "country"),
        comment: opt_str(obj, "comment"),
        extra: collect_extra(obj, TRANSACTION_KNOWN),
    })
}

#[derive(Clone, PartialEq)]
pub struct DashTransactionProduct {
    pub transaction_id: Option<String>,
    pub product_type: Option<RawNumber>,
    pub product_id: Option<String>,
    pub product_name: Option<String>,
    pub modification_id: Option<String>,
    pub modificator_name: Option<String>,
    pub modificator_barcode: Option<String>,
    pub modificator_product_code: Option<String>,
    pub weight_flag: Option<String>,
    pub num: Option<RawNumber>,
    pub time: Option<String>,
    pub workshop: Option<String>,
    pub barcode: Option<String>,
    pub product_code: Option<String>,
    pub tax_id: Option<String>,
    pub fiscal: Option<RawNumber>,
    pub nodiscount: Option<String>,
    pub payed_sum: Option<RawNumber>,
    pub product_sum: Option<RawNumber>,
    pub discount: Option<RawNumber>,
    pub bonus_sum: Option<RawNumber>,
    pub round_sum: Option<RawNumber>,
    pub client_id: Option<String>,
    pub promotion_id: Option<String>,
    pub cert_sum: Option<RawNumber>,
    pub product_cost: Option<RawNumber>,
    pub product_cost_netto: Option<RawNumber>,
    pub product_profit: Option<RawNumber>,
    pub product_profit_netto: Option<RawNumber>,
    pub bonus_accrual: Option<String>,
    pub tax_value: Option<String>,
    pub tax_type: Option<String>,
    pub tax_fiscal: Option<String>,
    pub category_id: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for DashTransactionProduct {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("DashTransactionProduct")
            .field("transaction_id", &self.transaction_id)
            .field("product_type", &self.product_type)
            .field("product_id", &self.product_id)
            .field("product_name", &self.product_name)
            .field("modification_id", &self.modification_id)
            .field("modificator_name", &self.modificator_name)
            .field("modificator_barcode", &self.modificator_barcode)
            .field("modificator_product_code", &self.modificator_product_code)
            .field("weight_flag", &self.weight_flag)
            .field("num", &self.num)
            .field("time", &self.time)
            .field("workshop", &self.workshop)
            .field("barcode", &self.barcode)
            .field("product_code", &self.product_code)
            .field("tax_id", &self.tax_id)
            .field("fiscal", &self.fiscal)
            .field("nodiscount", &self.nodiscount)
            .field("payed_sum", &self.payed_sum)
            .field("product_sum", &self.product_sum)
            .field("discount", &self.discount)
            .field("bonus_sum", &self.bonus_sum)
            .field("round_sum", &self.round_sum)
            .field("client_id", &self.client_id)
            .field("promotion_id", &self.promotion_id)
            .field("cert_sum", &self.cert_sum)
            .field("product_cost", &self.product_cost)
            .field("product_cost_netto", &self.product_cost_netto)
            .field("product_profit", &self.product_profit)
            .field("product_profit_netto", &self.product_profit_netto)
            .field("bonus_accrual", &self.bonus_accrual)
            .field("tax_value", &self.tax_value)
            .field("tax_type", &self.tax_type)
            .field("tax_fiscal", &self.tax_fiscal)
            .field("category_id", &self.category_id)
            .field("extra_len", &extra_len)
            .finish()
    }
}

const TRANSACTION_PRODUCT_KNOWN: &[&str] = &[
    "transaction_id",
    "product_type",
    "product_id",
    "product_name",
    "modification_id",
    "modificator_name",
    "modificator_barcode",
    "modificator_product_code",
    "weight_flag",
    "num",
    "time",
    "workshop",
    "barcode",
    "product_code",
    "tax_id",
    "fiscal",
    "nodiscount",
    "payed_sum",
    "product_sum",
    "discount",
    "bonus_sum",
    "round_sum",
    "client_id",
    "promotion_id",
    "cert_sum",
    "product_cost",
    "product_cost_netto",
    "product_profit",
    "product_profit_netto",
    "bonus_accrual",
    "tax_value",
    "tax_type",
    "tax_fiscal",
    "category_id",
];

pub fn parse_dash_transaction_product(
    value: &Value,
) -> Result<DashTransactionProduct, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("dash transaction product is not an object"));
    };
    Ok(DashTransactionProduct {
        transaction_id: opt_str(obj, "transaction_id"),
        product_type: opt_raw_number(obj, "product_type")?,
        product_id: opt_str(obj, "product_id"),
        product_name: opt_str(obj, "product_name"),
        modification_id: opt_str(obj, "modification_id"),
        modificator_name: opt_str(obj, "modificator_name"),
        modificator_barcode: opt_str(obj, "modificator_barcode"),
        modificator_product_code: opt_str(obj, "modificator_product_code"),
        weight_flag: opt_str(obj, "weight_flag"),
        num: opt_raw_number(obj, "num")?,
        time: opt_str(obj, "time"),
        workshop: opt_str(obj, "workshop"),
        barcode: opt_str(obj, "barcode"),
        product_code: opt_str(obj, "product_code"),
        tax_id: opt_str(obj, "tax_id"),
        fiscal: opt_raw_number(obj, "fiscal")?,
        nodiscount: opt_str(obj, "nodiscount"),
        payed_sum: opt_raw_number(obj, "payed_sum")?,
        product_sum: opt_raw_number(obj, "product_sum")?,
        discount: opt_raw_number(obj, "discount")?,
        bonus_sum: opt_raw_number(obj, "bonus_sum")?,
        round_sum: opt_raw_number(obj, "round_sum")?,
        client_id: opt_str(obj, "client_id"),
        promotion_id: opt_str(obj, "promotion_id"),
        cert_sum: opt_raw_number(obj, "cert_sum")?,
        product_cost: opt_raw_number(obj, "product_cost")?,
        product_cost_netto: opt_raw_number(obj, "product_cost_netto")?,
        product_profit: opt_raw_number(obj, "product_profit")?,
        product_profit_netto: opt_raw_number(obj, "product_profit_netto")?,
        bonus_accrual: opt_str(obj, "bonus_accrual"),
        tax_value: opt_str(obj, "tax_value"),
        tax_type: opt_str(obj, "tax_type"),
        tax_fiscal: opt_str(obj, "tax_fiscal"),
        category_id: opt_str(obj, "category_id"),
        extra: collect_extra(obj, TRANSACTION_PRODUCT_KNOWN),
    })
}

#[derive(Clone, PartialEq)]
pub struct DashTransactionHistory {
    pub transaction_id: Option<String>,
    pub type_history: Option<String>,
    pub time: Option<String>,
    pub spot_tablet_id: Option<String>,
    pub value: Option<String>,
    pub value2: Option<String>,
    pub value3: Option<String>,
    pub value_text: Option<String>,
    pub date: Option<String>,
    pub amount: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for DashTransactionHistory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        f.debug_struct("DashTransactionHistory")
            .field("transaction_id", &self.transaction_id)
            .field("type_history", &self.type_history)
            .field("time", &self.time)
            .field("spot_tablet_id", &self.spot_tablet_id)
            .field("value", &redacted(&self.value))
            .field("value2", &redacted(&self.value2))
            .field("value3", &redacted(&self.value3))
            .field("value_text", &redacted(&self.value_text))
            .field("date", &self.date)
            .field("amount", &self.amount)
            .field("extra_len", &extra_len)
            .finish()
    }
}

const HISTORY_KNOWN: &[&str] = &[
    "transaction_id",
    "type_history",
    "time",
    "spot_tablet_id",
    "value",
    "value2",
    "value3",
    "value_text",
    "date",
    "amount",
    "paymentSystem",
    "paymentSystemName",
    "merchantId",
    "rrn",
    "terminalId",
    "pan",
    "authCode",
];

pub fn parse_dash_transaction_history(
    value: &Value,
) -> Result<DashTransactionHistory, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("dash transaction history is not an object"));
    };
    Ok(DashTransactionHistory {
        transaction_id: opt_str(obj, "transaction_id"),
        type_history: opt_str(obj, "type_history"),
        time: opt_str(obj, "time"),
        spot_tablet_id: opt_str(obj, "spot_tablet_id"),
        value: opt_str(obj, "value"),
        value2: opt_str(obj, "value2"),
        value3: opt_str(obj, "value3"),
        value_text: opt_str(obj, "value_text"),
        date: opt_str(obj, "date"),
        amount: opt_raw_number(obj, "amount")?,
        extra: collect_extra(obj, HISTORY_KNOWN),
    })
}

#[derive(Clone, PartialEq)]
pub struct DashTransactionWriteoff {
    pub write_off_id: Option<String>,
    pub transaction_id: Option<String>,
    pub storage_id: Option<String>,
    pub to_storage: Option<String>,
    pub ingredient_id: Option<String>,
    pub product_id: Option<String>,
    pub modificator_id: Option<String>,
    pub prepack_id: Option<String>,
    pub weight: Option<RawNumber>,
    pub unit: Option<String>,
    pub cost: Option<RawNumber>,
    pub cost_netto: Option<RawNumber>,
    pub user_id: Option<String>,
    pub type_: Option<String>,
    pub time: Option<String>,
    pub reason: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for DashTransactionWriteoff {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("DashTransactionWriteoff")
            .field("write_off_id", &self.write_off_id)
            .field("transaction_id", &self.transaction_id)
            .field("storage_id", &self.storage_id)
            .field("to_storage", &self.to_storage)
            .field("ingredient_id", &self.ingredient_id)
            .field("product_id", &self.product_id)
            .field("modificator_id", &self.modificator_id)
            .field("prepack_id", &self.prepack_id)
            .field("weight", &self.weight)
            .field("unit", &self.unit)
            .field("cost", &self.cost)
            .field("cost_netto", &self.cost_netto)
            .field("user_id", &self.user_id)
            .field("type_", &self.type_)
            .field("time", &self.time)
            .field("reason", &self.reason)
            .field("extra_len", &extra_len)
            .finish()
    }
}

const WRITEOFF_KNOWN: &[&str] = &[
    "write_off_id",
    "transaction_id",
    "storage_id",
    "to_storage",
    "ingredient_id",
    "product_id",
    "modificator_id",
    "prepack_id",
    "weight",
    "unit",
    "cost",
    "cost_netto",
    "user_id",
    "type",
    "time",
    "reason",
];

pub fn parse_dash_transaction_writeoff(
    value: &Value,
) -> Result<DashTransactionWriteoff, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("dash transaction writeoff is not an object"));
    };
    Ok(DashTransactionWriteoff {
        write_off_id: opt_str(obj, "write_off_id"),
        transaction_id: opt_str(obj, "transaction_id"),
        storage_id: opt_str(obj, "storage_id"),
        to_storage: opt_str(obj, "to_storage"),
        ingredient_id: opt_str(obj, "ingredient_id"),
        product_id: opt_str(obj, "product_id"),
        modificator_id: opt_str(obj, "modificator_id"),
        prepack_id: opt_str(obj, "prepack_id"),
        weight: opt_raw_number(obj, "weight")?,
        unit: opt_str(obj, "unit"),
        cost: opt_raw_number(obj, "cost")?,
        cost_netto: opt_raw_number(obj, "cost_netto")?,
        user_id: opt_str(obj, "user_id"),
        type_: opt_str(obj, "type"),
        time: opt_str(obj, "time"),
        reason: opt_str(obj, "reason"),
        extra: collect_extra(obj, WRITEOFF_KNOWN),
    })
}

#[derive(Clone, PartialEq)]
pub struct DashAnalyticsCounters {
    pub revenue: Option<RawNumber>,
    pub profit: Option<RawNumber>,
    pub transactions: Option<String>,
    pub visitors: Option<String>,
    pub average_receipt: Option<RawNumber>,
    pub average_time: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for DashAnalyticsCounters {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("DashAnalyticsCounters")
            .field("revenue", &self.revenue)
            .field("profit", &self.profit)
            .field("transactions", &self.transactions)
            .field("visitors", &self.visitors)
            .field("average_receipt", &self.average_receipt)
            .field("average_time", &self.average_time)
            .field("extra_len", &extra_len)
            .finish()
    }
}

const COUNTERS_KNOWN: &[&str] = &[
    "revenue",
    "profit",
    "transactions",
    "visitors",
    "average_receipt",
    "average_time",
];

fn parse_analytics_counters(value: &Value) -> Result<DashAnalyticsCounters, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("dash analytics counters is not an object"));
    };
    Ok(DashAnalyticsCounters {
        revenue: opt_raw_number(obj, "revenue")?,
        profit: opt_raw_number(obj, "profit")?,
        transactions: opt_str(obj, "transactions"),
        visitors: opt_str(obj, "visitors"),
        average_receipt: opt_raw_number(obj, "average_receipt")?,
        average_time: opt_raw_number(obj, "average_time")?,
        extra: collect_extra(obj, COUNTERS_KNOWN),
    })
}

fn parse_raw_number_array(value: &Value) -> Result<Vec<RawNumber>, PosterError> {
    let Some(items) = value.as_array() else {
        return Err(invalid("dash analytics series is not an array"));
    };
    items
        .iter()
        .map(|item| parse_raw_number(item, "dash analytics series"))
        .collect()
}

#[derive(Clone, PartialEq)]
pub struct DashAnalyticsSummary {
    pub data: Vec<RawNumber>,
    pub data_hourly: Vec<RawNumber>,
    pub data_weekday: Vec<RawNumber>,
    pub counters: Option<DashAnalyticsCounters>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for DashAnalyticsSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("DashAnalyticsSummary")
            .field("data_len", &self.data.len())
            .field("data_hourly_len", &self.data_hourly.len())
            .field("data_weekday_len", &self.data_weekday.len())
            .field("counters", &self.counters)
            .field("extra_len", &extra_len)
            .finish()
    }
}

const ANALYTICS_SUMMARY_KNOWN: &[&str] = &["data", "data_hourly", "data_weekday", "counters"];

#[derive(Clone, PartialEq)]
pub struct DashAnalyticsRow {
    pub user_id: Option<String>,
    pub name: Option<String>,
    pub sum: Option<RawNumber>,
    pub profit: Option<RawNumber>,
    pub revenue: Option<RawNumber>,
    pub clients: Option<RawNumber>,
    pub middle_time: Option<RawNumber>,
    pub client_id: Option<String>,
    pub firstname: Option<String>,
    pub lastname: Option<String>,
    pub payed_cash: Option<RawNumber>,
    pub payed_card: Option<RawNumber>,
    pub payed_third_party: Option<RawNumber>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub transaction_id: Option<String>,
    pub transactions: Option<RawNumber>,
    pub visitors: Option<RawNumber>,
    pub average_receipt: Option<RawNumber>,
    pub average_time: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for DashAnalyticsRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        f.debug_struct("DashAnalyticsRow")
            .field("user_id", &self.user_id)
            .field("name", &redacted(&self.name))
            .field("sum", &self.sum)
            .field("profit", &self.profit)
            .field("revenue", &self.revenue)
            .field("clients", &self.clients)
            .field("middle_time", &self.middle_time)
            .field("client_id", &self.client_id)
            .field("firstname", &redacted(&self.firstname))
            .field("lastname", &redacted(&self.lastname))
            .field("payed_cash", &self.payed_cash)
            .field("payed_card", &self.payed_card)
            .field("payed_third_party", &self.payed_third_party)
            .field("phone", &redacted(&self.phone))
            .field("email", &redacted(&self.email))
            .field("transaction_id", &self.transaction_id)
            .field("transactions", &self.transactions)
            .field("visitors", &self.visitors)
            .field("average_receipt", &self.average_receipt)
            .field("average_time", &self.average_time)
            .field("extra_len", &extra_len)
            .finish()
    }
}

const ANALYTICS_ROW_KNOWN: &[&str] = &[
    "user_id",
    "name",
    "sum",
    "profit",
    "revenue",
    "clients",
    "middle_time",
    "client_id",
    "firstname",
    "lastname",
    "payed_cash",
    "payed_card",
    "payed_third_party",
    "phone",
    "email",
    "transaction_id",
    "transactions",
    "visitors",
    "average_receipt",
    "average_time",
    "data",
    "data_hourly",
    "data_weekday",
    "counters",
];

fn parse_dash_analytics_row(value: &Value) -> Result<DashAnalyticsRow, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("dash analytics row is not an object"));
    };
    Ok(DashAnalyticsRow {
        user_id: opt_str(obj, "user_id"),
        name: opt_str(obj, "name"),
        sum: opt_raw_number(obj, "sum")?,
        profit: opt_raw_number(obj, "profit")?,
        revenue: opt_raw_number(obj, "revenue")?,
        clients: opt_raw_number(obj, "clients")?,
        middle_time: opt_raw_number(obj, "middle_time")?,
        client_id: opt_str(obj, "client_id"),
        firstname: opt_str(obj, "firstname"),
        lastname: opt_str(obj, "lastname"),
        payed_cash: opt_raw_number(obj, "payed_cash")?,
        payed_card: opt_raw_number(obj, "payed_card")?,
        payed_third_party: opt_raw_number(obj, "payed_third_party")?,
        phone: opt_str(obj, "phone"),
        email: opt_str(obj, "email"),
        transaction_id: opt_str(obj, "transaction_id"),
        transactions: opt_raw_number(obj, "transactions")?,
        visitors: opt_raw_number(obj, "visitors")?,
        average_receipt: opt_raw_number(obj, "average_receipt")?,
        average_time: opt_raw_number(obj, "average_time")?,
        extra: collect_extra(obj, ANALYTICS_ROW_KNOWN),
    })
}

#[derive(Clone, PartialEq)]
pub enum DashAnalytics {
    Summary(Box<DashAnalyticsSummary>),
    Rows(Vec<DashAnalyticsRow>),
}

impl std::fmt::Debug for DashAnalytics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Summary(summary) => f.debug_tuple("Summary").field(summary).finish(),
            Self::Rows(rows) => f.debug_tuple("Rows").field(&rows.len()).finish(),
        }
    }
}

// The default form returns a summary object; entity-filtered forms
// (for example type=waiters) return an array of rows.
pub fn parse_dash_analytics(value: &Value) -> Result<DashAnalytics, PosterError> {
    if let Some(items) = value.as_array() {
        return Ok(DashAnalytics::Rows(
            items
                .iter()
                .map(parse_dash_analytics_row)
                .collect::<Result<_, _>>()?,
        ));
    }
    let Some(obj) = value.as_object() else {
        return Err(invalid("dash analytics is neither an object nor an array"));
    };
    let data = match obj.get("data") {
        None | Some(Value::Null) => Vec::new(),
        Some(series) => parse_raw_number_array(series)?,
    };
    let data_hourly = match obj.get("data_hourly") {
        None | Some(Value::Null) => Vec::new(),
        Some(series) => parse_raw_number_array(series)?,
    };
    let data_weekday = match obj.get("data_weekday") {
        None | Some(Value::Null) => Vec::new(),
        Some(series) => parse_raw_number_array(series)?,
    };
    let counters = match obj.get("counters") {
        None | Some(Value::Null) => None,
        Some(counters) => Some(parse_analytics_counters(counters)?),
    };
    Ok(DashAnalytics::Summary(Box::new(DashAnalyticsSummary {
        data,
        data_hourly,
        data_weekday,
        counters,
        extra: collect_extra(obj, ANALYTICS_SUMMARY_KNOWN),
    })))
}

#[derive(Clone, PartialEq)]
pub struct DashProductSale {
    pub product_name: Option<String>,
    pub product_id: Option<String>,
    pub modification_id: Option<String>,
    pub modification_name: Option<String>,
    pub category_id: Option<String>,
    pub left: Option<String>,
    pub right: Option<String>,
    pub price: Option<RawNumber>,
    pub count: Option<RawNumber>,
    pub weight_flag: Option<String>,
    pub payed_sum: Option<RawNumber>,
    pub product_sum: Option<RawNumber>,
    pub product_profit: Option<RawNumber>,
    pub product_profit_netto: Option<RawNumber>,
    pub discount: Option<RawNumber>,
    pub delete_: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for DashProductSale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("DashProductSale")
            .field("product_name", &self.product_name)
            .field("product_id", &self.product_id)
            .field("modification_id", &self.modification_id)
            .field("modification_name", &self.modification_name)
            .field("category_id", &self.category_id)
            .field("left", &self.left)
            .field("right", &self.right)
            .field("price", &self.price)
            .field("count", &self.count)
            .field("weight_flag", &self.weight_flag)
            .field("payed_sum", &self.payed_sum)
            .field("product_sum", &self.product_sum)
            .field("product_profit", &self.product_profit)
            .field("product_profit_netto", &self.product_profit_netto)
            .field("discount", &self.discount)
            .field("delete_", &self.delete_)
            .field("extra_len", &extra_len)
            .finish()
    }
}

const PRODUCT_SALE_KNOWN: &[&str] = &[
    "product_name",
    "product_id",
    "modification_id",
    "modification_name",
    "category_id",
    "left",
    "right",
    "price",
    "count",
    "weight_flag",
    "payed_sum",
    "product_sum",
    "product_profit",
    "product_profit_netto",
    "discount",
    "delete",
];

pub fn parse_dash_product_sale(value: &Value) -> Result<DashProductSale, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("dash product sale is not an object"));
    };
    Ok(DashProductSale {
        product_name: opt_str(obj, "product_name"),
        product_id: opt_str(obj, "product_id"),
        modification_id: opt_str(obj, "modification_id"),
        modification_name: opt_str(obj, "modification_name"),
        category_id: opt_str(obj, "category_id"),
        left: opt_str(obj, "left"),
        right: opt_str(obj, "right"),
        price: opt_raw_number(obj, "price")?,
        count: opt_raw_number(obj, "count")?,
        weight_flag: opt_str(obj, "weight_flag"),
        payed_sum: opt_raw_number(obj, "payed_sum")?,
        product_sum: opt_raw_number(obj, "product_sum")?,
        product_profit: opt_raw_number(obj, "product_profit")?,
        product_profit_netto: opt_raw_number(obj, "product_profit_netto")?,
        discount: opt_raw_number(obj, "discount")?,
        delete_: opt_str(obj, "delete"),
        extra: collect_extra(obj, PRODUCT_SALE_KNOWN),
    })
}

#[derive(Clone, PartialEq)]
pub struct DashCategorySale {
    pub revenue: Option<RawNumber>,
    pub profit: Option<RawNumber>,
    pub profit_netto: Option<RawNumber>,
    pub count: Option<RawNumber>,
    pub category_name: Option<String>,
    pub category_id: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for DashCategorySale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("DashCategorySale")
            .field("revenue", &self.revenue)
            .field("profit", &self.profit)
            .field("profit_netto", &self.profit_netto)
            .field("count", &self.count)
            .field("category_name", &self.category_name)
            .field("category_id", &self.category_id)
            .field("extra_len", &extra_len)
            .finish()
    }
}

const CATEGORY_SALE_KNOWN: &[&str] = &[
    "revenue",
    "profit",
    "profit_netto",
    "count",
    "category_name",
    "category_id",
];

pub fn parse_dash_category_sale(value: &Value) -> Result<DashCategorySale, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("dash category sale is not an object"));
    };
    Ok(DashCategorySale {
        revenue: opt_raw_number(obj, "revenue")?,
        profit: opt_raw_number(obj, "profit")?,
        profit_netto: opt_raw_number(obj, "profit_netto")?,
        count: opt_raw_number(obj, "count")?,
        category_name: opt_str(obj, "category_name"),
        category_id: opt_str(obj, "category_id"),
        extra: collect_extra(obj, CATEGORY_SALE_KNOWN),
    })
}

#[derive(Clone, PartialEq)]
pub struct DashClientSale {
    pub client_id: Option<String>,
    pub firstname: Option<String>,
    pub lastname: Option<String>,
    pub sum: Option<RawNumber>,
    pub profit: Option<RawNumber>,
    pub profit_netto: Option<RawNumber>,
    pub revenue: Option<RawNumber>,
    pub clients: Option<RawNumber>,
    pub middle_invoice: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for DashClientSale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        f.debug_struct("DashClientSale")
            .field("client_id", &self.client_id)
            .field("firstname", &redacted(&self.firstname))
            .field("lastname", &redacted(&self.lastname))
            .field("sum", &self.sum)
            .field("profit", &self.profit)
            .field("profit_netto", &self.profit_netto)
            .field("revenue", &self.revenue)
            .field("clients", &self.clients)
            .field("middle_invoice", &self.middle_invoice)
            .field("extra_len", &extra_len)
            .finish()
    }
}

const CLIENT_SALE_KNOWN: &[&str] = &[
    "client_id",
    "firstname",
    "lastname",
    "sum",
    "profit",
    "profit_netto",
    "revenue",
    "clients",
    "middle_invoice",
];

pub fn parse_dash_client_sale(value: &Value) -> Result<DashClientSale, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("dash client sale is not an object"));
    };
    Ok(DashClientSale {
        client_id: opt_str(obj, "client_id"),
        firstname: opt_str(obj, "firstname"),
        lastname: opt_str(obj, "lastname"),
        sum: opt_raw_number(obj, "sum")?,
        profit: opt_raw_number(obj, "profit")?,
        profit_netto: opt_raw_number(obj, "profit_netto")?,
        revenue: opt_raw_number(obj, "revenue")?,
        clients: opt_raw_number(obj, "clients")?,
        middle_invoice: opt_raw_number(obj, "middle_invoice")?,
        extra: collect_extra(obj, CLIENT_SALE_KNOWN),
    })
}

#[derive(Clone, PartialEq)]
pub struct DashWaiterSale {
    pub user_id: Option<String>,
    pub name: Option<String>,
    pub revenue: Option<RawNumber>,
    pub profit: Option<RawNumber>,
    pub profit_netto: Option<RawNumber>,
    pub clients: Option<RawNumber>,
    pub middle_invoice: Option<RawNumber>,
    pub middle_time: Option<RawNumber>,
    pub worked_time: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for DashWaiterSale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        f.debug_struct("DashWaiterSale")
            .field("user_id", &self.user_id)
            .field("name", &redacted(&self.name))
            .field("revenue", &self.revenue)
            .field("profit", &self.profit)
            .field("profit_netto", &self.profit_netto)
            .field("clients", &self.clients)
            .field("middle_invoice", &self.middle_invoice)
            .field("middle_time", &self.middle_time)
            .field("worked_time", &self.worked_time)
            .field("extra_len", &extra_len)
            .finish()
    }
}

const WAITER_SALE_KNOWN: &[&str] = &[
    "user_id",
    "name",
    "revenue",
    "profit",
    "profit_netto",
    "clients",
    "middle_invoice",
    "middle_time",
    "worked_time",
];

pub fn parse_dash_waiter_sale(value: &Value) -> Result<DashWaiterSale, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("dash waiter sale is not an object"));
    };
    Ok(DashWaiterSale {
        user_id: opt_str(obj, "user_id"),
        name: opt_str(obj, "name"),
        revenue: opt_raw_number(obj, "revenue")?,
        profit: opt_raw_number(obj, "profit")?,
        profit_netto: opt_raw_number(obj, "profit_netto")?,
        clients: opt_raw_number(obj, "clients")?,
        middle_invoice: opt_raw_number(obj, "middle_invoice")?,
        middle_time: opt_raw_number(obj, "middle_time")?,
        worked_time: opt_raw_number(obj, "worked_time")?,
        extra: collect_extra(obj, WAITER_SALE_KNOWN),
    })
}

#[derive(Clone, PartialEq)]
pub struct DashSpotsSales {
    pub revenue: Option<RawNumber>,
    pub profit: Option<RawNumber>,
    pub profit_netto: Option<RawNumber>,
    pub clients: Option<RawNumber>,
    pub middle_invoice: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for DashSpotsSales {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("DashSpotsSales")
            .field("revenue", &self.revenue)
            .field("profit", &self.profit)
            .field("profit_netto", &self.profit_netto)
            .field("clients", &self.clients)
            .field("middle_invoice", &self.middle_invoice)
            .field("extra_len", &extra_len)
            .finish()
    }
}

const SPOTS_SALES_KNOWN: &[&str] = &[
    "revenue",
    "profit",
    "profit_netto",
    "clients",
    "middle_invoice",
];

pub fn parse_dash_spots_sales(value: &Value) -> Result<DashSpotsSales, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("dash spots sales is not an object"));
    };
    Ok(DashSpotsSales {
        revenue: opt_raw_number(obj, "revenue")?,
        profit: opt_raw_number(obj, "profit")?,
        profit_netto: opt_raw_number(obj, "profit_netto")?,
        clients: opt_raw_number(obj, "clients")?,
        middle_invoice: opt_raw_number(obj, "middle_invoice")?,
        extra: collect_extra(obj, SPOTS_SALES_KNOWN),
    })
}

#[derive(Clone, PartialEq)]
pub struct DashPaymentDay {
    pub date: Option<RawNumber>,
    pub payed_cash_sum: Option<RawNumber>,
    pub payed_card_sum: Option<RawNumber>,
    pub payed_third_party_sum: Option<RawNumber>,
    pub payed_cert_in_sum: Option<RawNumber>,
    pub payed_cert_out_sum: Option<RawNumber>,
    pub payed_ewallet_sum: Option<RawNumber>,
    pub payed_bonus_sum: Option<RawNumber>,
    pub payed_incust_sum: Option<RawNumber>,
    pub payed_sum_sum: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for DashPaymentDay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("DashPaymentDay")
            .field("date", &self.date)
            .field("payed_cash_sum", &self.payed_cash_sum)
            .field("payed_card_sum", &self.payed_card_sum)
            .field("payed_third_party_sum", &self.payed_third_party_sum)
            .field("payed_cert_in_sum", &self.payed_cert_in_sum)
            .field("payed_cert_out_sum", &self.payed_cert_out_sum)
            .field("payed_ewallet_sum", &self.payed_ewallet_sum)
            .field("payed_bonus_sum", &self.payed_bonus_sum)
            .field("payed_incust_sum", &self.payed_incust_sum)
            .field("payed_sum_sum", &self.payed_sum_sum)
            .field("extra_len", &extra_len)
            .finish()
    }
}

const PAYMENT_SUM_KNOWN: &[&str] = &[
    "date",
    "payed_cash_sum",
    "payed_card_sum",
    "payed_third_party_sum",
    "payed_cert_in_sum",
    "payed_cert_out_sum",
    "payed_ewallet_sum",
    "payed_bonus_sum",
    "payed_incust_sum",
    "payed_sum_sum",
];

fn parse_payment_sums(
    obj: &Map<String, Value>,
) -> Result<(DashPaymentDay, BTreeMap<String, Value>), PosterError> {
    Ok((
        DashPaymentDay {
            date: opt_raw_number(obj, "date")?,
            payed_cash_sum: opt_raw_number(obj, "payed_cash_sum")?,
            payed_card_sum: opt_raw_number(obj, "payed_card_sum")?,
            payed_third_party_sum: opt_raw_number(obj, "payed_third_party_sum")?,
            payed_cert_in_sum: opt_raw_number(obj, "payed_cert_in_sum")?,
            payed_cert_out_sum: opt_raw_number(obj, "payed_cert_out_sum")?,
            payed_ewallet_sum: opt_raw_number(obj, "payed_ewallet_sum")?,
            payed_bonus_sum: opt_raw_number(obj, "payed_bonus_sum")?,
            payed_incust_sum: opt_raw_number(obj, "payed_incust_sum")?,
            payed_sum_sum: opt_raw_number(obj, "payed_sum_sum")?,
            extra: BTreeMap::new(),
        },
        collect_extra(obj, PAYMENT_SUM_KNOWN),
    ))
}

pub fn parse_dash_payment_day(value: &Value) -> Result<DashPaymentDay, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("dash payment day is not an object"));
    };
    let (mut day, extra) = parse_payment_sums(obj)?;
    day.extra = extra;
    Ok(day)
}

#[derive(Clone, PartialEq)]
pub struct DashPaymentsReport {
    pub days: Vec<DashPaymentDay>,
    pub total: Option<DashPaymentDay>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for DashPaymentsReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("DashPaymentsReport")
            .field("days_len", &self.days.len())
            .field("total_present", &self.total.is_some())
            .field("extra_len", &extra_len)
            .finish()
    }
}

const PAYMENTS_REPORT_KNOWN: &[&str] = &["days", "total"];

pub fn parse_dash_payments_report(value: &Value) -> Result<DashPaymentsReport, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("dash payments report is not an object"));
    };
    let days = match obj.get("days") {
        None | Some(Value::Null) => Vec::new(),
        Some(items) => {
            let Some(array) = items.as_array() else {
                return Err(invalid("dash payments report days is not an array"));
            };
            array
                .iter()
                .map(parse_dash_payment_day)
                .collect::<Result<_, _>>()?
        }
    };
    let total = match obj.get("total") {
        None | Some(Value::Null) => None,
        Some(total) => Some(parse_dash_payment_day(total)?),
    };
    Ok(DashPaymentsReport {
        days,
        total,
        extra: collect_extra(obj, PAYMENTS_REPORT_KNOWN),
    })
}

#[cfg(test)]
mod tests;
