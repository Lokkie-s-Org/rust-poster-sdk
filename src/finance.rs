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
pub struct GetCashShiftsParams {
    pub spot_id: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub timezones: Option<String>,
}

impl GetCashShiftsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(spot_id) = self.spot_id {
            pairs.push(("spot_id".to_string(), spot_id.to_string()));
        }
        if let Some(date_from) = &self.date_from {
            pairs.push(("dateFrom".to_string(), date_from.clone()));
        }
        if let Some(date_to) = &self.date_to {
            pairs.push(("dateTo".to_string(), date_to.clone()));
        }
        if let Some(timezones) = &self.timezones {
            pairs.push(("timezones".to_string(), timezones.clone()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetCashShiftParams {
    pub cash_shift_id: i64,
}

impl GetCashShiftParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        vec![("cash_shift_id".to_string(), self.cash_shift_id.to_string())]
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetCashShiftTransactionsParams {
    pub shift_id: i64,
}

impl GetCashShiftTransactionsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        vec![("shift_id".to_string(), self.shift_id.to_string())]
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetCashShiftTransactionParams {
    pub cash_shift_transaction_id: i64,
}

impl GetCashShiftTransactionParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        vec![(
            "cash_shift_transaction_id".to_string(),
            self.cash_shift_transaction_id.to_string(),
        )]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpenCashShiftParams {
    pub spot_id: i64,
    pub user_id: i64,
    pub amount: RawNumber,
    pub time: String,
    pub is_fiscal: Option<i64>,
}

impl Default for OpenCashShiftParams {
    fn default() -> Self {
        Self {
            spot_id: 0,
            user_id: 0,
            amount: RawNumber::Integer(0),
            time: String::new(),
            is_fiscal: None,
        }
    }
}

impl OpenCashShiftParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("spot_id".to_string(), Value::from(self.spot_id));
        map.insert("user_id".to_string(), Value::from(self.user_id));
        map.insert(
            "amount".to_string(),
            match &self.amount {
                RawNumber::Integer(n) => Value::from(*n),
                RawNumber::Raw(v) => v.clone(),
            },
        );
        map.insert("time".to_string(), Value::String(self.time.clone()));
        put_int(&mut map, "is_fiscal", &self.is_fiscal);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CloseCashShiftParams {
    pub cash_shift_id: i64,
    pub user_id: i64,
    pub amount: RawNumber,
    pub time: String,
    pub is_fiscal: Option<i64>,
    pub comment: Option<String>,
}

impl Default for CloseCashShiftParams {
    fn default() -> Self {
        Self {
            cash_shift_id: 0,
            user_id: 0,
            amount: RawNumber::Integer(0),
            time: String::new(),
            is_fiscal: None,
            comment: None,
        }
    }
}

impl CloseCashShiftParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("cash_shift_id".to_string(), Value::from(self.cash_shift_id));
        map.insert("user_id".to_string(), Value::from(self.user_id));
        map.insert(
            "amount".to_string(),
            match &self.amount {
                RawNumber::Integer(n) => Value::from(*n),
                RawNumber::Raw(v) => v.clone(),
            },
        );
        map.insert("time".to_string(), Value::String(self.time.clone()));
        put_int(&mut map, "is_fiscal", &self.is_fiscal);
        put_str(&mut map, "comment", &self.comment);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateCashShiftTransactionParams {
    pub cash_shift_id: i64,
    pub type_id: i64,
    pub category_id: i64,
    pub user_id: i64,
    pub amount: RawNumber,
    pub time: String,
    pub is_fiscal: Option<i64>,
    pub comment: Option<String>,
}

impl Default for CreateCashShiftTransactionParams {
    fn default() -> Self {
        Self {
            cash_shift_id: 0,
            type_id: 0,
            category_id: 0,
            user_id: 0,
            amount: RawNumber::Integer(0),
            time: String::new(),
            is_fiscal: None,
            comment: None,
        }
    }
}

impl CreateCashShiftTransactionParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("cash_shift_id".to_string(), Value::from(self.cash_shift_id));
        map.insert("type_id".to_string(), Value::from(self.type_id));
        map.insert("category_id".to_string(), Value::from(self.category_id));
        map.insert("user_id".to_string(), Value::from(self.user_id));
        map.insert(
            "amount".to_string(),
            match &self.amount {
                RawNumber::Integer(n) => Value::from(*n),
                RawNumber::Raw(v) => v.clone(),
            },
        );
        map.insert("time".to_string(), Value::String(self.time.clone()));
        put_int(&mut map, "is_fiscal", &self.is_fiscal);
        put_str(&mut map, "comment", &self.comment);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateCashShiftTransactionParams {
    pub cash_shift_transaction_id: i64,
    pub type_id: Option<i64>,
    pub category_id: i64,
    pub user_id: Option<i64>,
    pub amount: Option<RawNumber>,
    pub time: Option<String>,
    pub is_fiscal: Option<i64>,
    pub comment: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemoveCashShiftTransactionParams {
    pub cash_shift_transaction_id: i64,
}

impl RemoveCashShiftTransactionParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "cash_shift_transaction_id".to_string(),
            Value::from(self.cash_shift_transaction_id),
        );
        Value::Object(map)
    }
}

#[derive(Clone, PartialEq)]
pub struct CashShift {
    pub cash_shift_id: i64,
    pub spot_id: Option<i64>,
    pub timestart: Option<i64>,
    pub timeend: Option<i64>,
    pub date_start: Option<String>,
    pub date_end: Option<String>,
    pub amount_start: Option<RawNumber>,
    pub amount_end: Option<RawNumber>,
    pub amount_debit: Option<RawNumber>,
    pub amount_sell_cash: Option<RawNumber>,
    pub amount_sell_card: Option<RawNumber>,
    pub amount_credit: Option<RawNumber>,
    pub amount_collection: Option<RawNumber>,
    pub user_id_start: Option<i64>,
    pub user_id_end: Option<i64>,
    pub comment: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for CashShift {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("CashShift")
            .field("cash_shift_id", &self.cash_shift_id)
            .field("spot_id", &self.spot_id)
            .field("timestart", &self.timestart)
            .field("timeend", &self.timeend)
            .field(
                "date_start",
                &self.date_start.as_ref().map(|_| "<redacted>"),
            )
            .field("date_end", &self.date_end.as_ref().map(|_| "<redacted>"))
            .field("amount_start", &self.amount_start)
            .field("amount_end", &self.amount_end)
            .field("amount_debit", &self.amount_debit)
            .field("amount_sell_cash", &self.amount_sell_cash)
            .field("amount_sell_card", &self.amount_sell_card)
            .field("amount_credit", &self.amount_credit)
            .field("amount_collection", &self.amount_collection)
            .field("user_id_start", &self.user_id_start)
            .field("user_id_end", &self.user_id_end)
            .field("comment", &self.comment.as_ref().map(|_| "<redacted>"))
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_cash_shift(value: &Value) -> Result<CashShift, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("cash shift is not an object"));
    };
    let Some(cash_shift_id) = obj.get("cash_shift_id").and_then(int_like) else {
        return Err(invalid("cash shift missing numeric cash_shift_id"));
    };
    const KNOWN: &[&str] = &[
        "cash_shift_id",
        "spot_id",
        "timestart",
        "timeend",
        "date_start",
        "date_end",
        "amount_start",
        "amount_end",
        "amount_debit",
        "amount_sell_cash",
        "amount_sell_card",
        "amount_credit",
        "amount_collection",
        "user_id_start",
        "user_id_end",
        "comment",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(CashShift {
        cash_shift_id,
        spot_id: opt_int(obj, "spot_id")?,
        timestart: opt_int(obj, "timestart")?,
        timeend: opt_int(obj, "timeend")?,
        date_start: opt_str(obj, "date_start"),
        date_end: opt_str(obj, "date_end"),
        amount_start: opt_raw_number(obj, "amount_start")?,
        amount_end: opt_raw_number(obj, "amount_end")?,
        amount_debit: opt_raw_number(obj, "amount_debit")?,
        amount_sell_cash: opt_raw_number(obj, "amount_sell_cash")?,
        amount_sell_card: opt_raw_number(obj, "amount_sell_card")?,
        amount_credit: opt_raw_number(obj, "amount_credit")?,
        amount_collection: opt_raw_number(obj, "amount_collection")?,
        user_id_start: opt_int(obj, "user_id_start")?,
        user_id_end: opt_int(obj, "user_id_end")?,
        comment: opt_str(obj, "comment"),
        extra,
    })
}

#[derive(Clone, PartialEq)]
pub struct CashShiftTransaction {
    pub shift_tr_id: i64,
    pub shift_id: Option<i64>,
    pub time: Option<i64>,
    pub type_: Option<i64>,
    pub tr_amount: Option<RawNumber>,
    pub user_id: Option<i64>,
    pub comment: Option<String>,
    pub shift_tr_id_edit: Option<i64>,
    pub user_id_edit: Option<i64>,
    pub edit_time: Option<i64>,
    pub edit: Option<i64>,
    pub deleted: Option<i64>,
    pub is_fiscal: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for CashShiftTransaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("CashShiftTransaction")
            .field("shift_tr_id", &self.shift_tr_id)
            .field("shift_id", &self.shift_id)
            .field("time", &self.time)
            .field("type_", &self.type_)
            .field("tr_amount", &self.tr_amount)
            .field("user_id", &self.user_id)
            .field("comment", &self.comment.as_ref().map(|_| "<redacted>"))
            .field("shift_tr_id_edit", &self.shift_tr_id_edit)
            .field("user_id_edit", &self.user_id_edit)
            .field("edit_time", &self.edit_time)
            .field("edit", &self.edit)
            .field("deleted", &self.deleted)
            .field("is_fiscal", &self.is_fiscal)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_cash_shift_transaction(value: &Value) -> Result<CashShiftTransaction, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("cash shift transaction is not an object"));
    };
    let Some(shift_tr_id) = obj.get("shift_tr_id").and_then(int_like) else {
        return Err(invalid(
            "cash shift transaction missing numeric shift_tr_id",
        ));
    };
    const KNOWN: &[&str] = &[
        "shift_tr_id",
        "shift_id",
        "time",
        "type",
        "tr_amount",
        "user_id",
        "comment",
        "shift_tr_id_edit",
        "user_id_edit",
        "edit_time",
        "edit",
        "delete",
        "is_fiscal",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(CashShiftTransaction {
        shift_tr_id,
        shift_id: opt_int(obj, "shift_id")?,
        time: opt_int(obj, "time")?,
        type_: opt_int(obj, "type")?,
        tr_amount: opt_raw_number(obj, "tr_amount")?,
        user_id: opt_int(obj, "user_id")?,
        comment: opt_str(obj, "comment"),
        shift_tr_id_edit: opt_int(obj, "shift_tr_id_edit")?,
        user_id_edit: opt_int(obj, "user_id_edit")?,
        edit_time: opt_int(obj, "edit_time")?,
        edit: opt_int(obj, "edit")?,
        deleted: opt_int(obj, "delete")?,
        is_fiscal: opt_int(obj, "is_fiscal")?,
        extra,
    })
}

pub fn parse_response_object_id(
    envelope: &Value,
    operation: &'static str,
    field: &str,
) -> Result<i64, PosterError> {
    envelope
        .get("response")
        .and_then(|r| r.get(field))
        .and_then(int_like)
        .ok_or(PosterError::OutcomeUnknown { operation })
}

pub fn parse_response_bool_ack(
    envelope: &Value,
    operation: &'static str,
) -> Result<bool, PosterError> {
    envelope
        .get("response")
        .and_then(Value::as_bool)
        .ok_or(PosterError::OutcomeUnknown { operation })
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

fn raw_number_value(value: &RawNumber) -> Value {
    match value {
        RawNumber::Integer(n) => Value::from(*n),
        RawNumber::Raw(v) => v.clone(),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetTransactionsParams {
    pub account_id: Option<i64>,
    pub category_id: Option<i64>,
    pub type_: Option<i64>,
    pub account_type: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub pretty: Option<String>,
    pub timezone: Option<String>,
}

impl GetTransactionsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(account_id) = self.account_id {
            pairs.push(("account_id".to_string(), account_id.to_string()));
        }
        if let Some(category_id) = self.category_id {
            pairs.push(("category_id".to_string(), category_id.to_string()));
        }
        if let Some(type_) = self.type_ {
            pairs.push(("type".to_string(), type_.to_string()));
        }
        if let Some(account_type) = &self.account_type {
            pairs.push(("account_type".to_string(), account_type.clone()));
        }
        if let Some(date_from) = &self.date_from {
            pairs.push(("dateFrom".to_string(), date_from.clone()));
        }
        if let Some(date_to) = &self.date_to {
            pairs.push(("dateTo".to_string(), date_to.clone()));
        }
        if let Some(pretty) = &self.pretty {
            pairs.push(("pretty".to_string(), pretty.clone()));
        }
        if let Some(timezone) = &self.timezone {
            pairs.push(("timezone".to_string(), timezone.clone()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetTransactionParams {
    pub transaction_id: Option<i64>,
}

impl GetTransactionParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        match self.transaction_id {
            Some(transaction_id) => {
                vec![("transaction_id".to_string(), transaction_id.to_string())]
            }
            None => Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateTransactionsParams {
    pub id: Option<i64>,
    pub type_: i64,
    pub category: String,
    pub user_id: Option<i64>,
    pub date: Option<String>,
    pub comment: Option<String>,
    pub agreement_date: Option<String>,
    pub amount_from: Option<RawNumber>,
    pub account_from: Option<String>,
    pub amount_to: RawNumber,
    pub account_to: String,
}

impl Default for CreateTransactionsParams {
    fn default() -> Self {
        Self {
            id: None,
            type_: 0,
            category: String::new(),
            user_id: None,
            date: None,
            comment: None,
            agreement_date: None,
            amount_from: None,
            account_from: None,
            amount_to: RawNumber::Integer(0),
            account_to: String::new(),
        }
    }
}

impl CreateTransactionsParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "id", &self.id);
        map.insert("type".to_string(), Value::from(self.type_));
        map.insert("category".to_string(), Value::String(self.category.clone()));
        put_int(&mut map, "user_id", &self.user_id);
        put_str(&mut map, "date", &self.date);
        put_str(&mut map, "comment", &self.comment);
        put_str(&mut map, "agreement_date", &self.agreement_date);
        put_raw_number(&mut map, "amount_from", &self.amount_from);
        put_str(&mut map, "account_from", &self.account_from);
        map.insert("amount_to".to_string(), raw_number_value(&self.amount_to));
        map.insert(
            "account_to".to_string(),
            Value::String(self.account_to.clone()),
        );
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateTransactionsParams {
    pub transaction_id: i64,
    pub type_: Option<i64>,
    pub category: Option<String>,
    pub user_id: Option<i64>,
    pub date: Option<String>,
    pub comment: Option<String>,
    pub agreement_date: Option<String>,
    pub amount_from: Option<RawNumber>,
    pub account_from: Option<String>,
    pub amount_to: Option<RawNumber>,
    pub account_to: Option<String>,
}

impl UpdateTransactionsParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "transaction_id".to_string(),
            Value::from(self.transaction_id),
        );
        put_int(&mut map, "type", &self.type_);
        put_str(&mut map, "category", &self.category);
        put_int(&mut map, "user_id", &self.user_id);
        put_str(&mut map, "date", &self.date);
        put_str(&mut map, "comment", &self.comment);
        put_str(&mut map, "agreement_date", &self.agreement_date);
        put_raw_number(&mut map, "amount_from", &self.amount_from);
        put_str(&mut map, "account_from", &self.account_from);
        put_raw_number(&mut map, "amount_to", &self.amount_to);
        put_str(&mut map, "account_to", &self.account_to);
        Value::Object(map)
    }
}

#[derive(Clone, PartialEq)]
pub struct FinanceTransaction {
    pub transaction_id: i64,
    pub account_id: Option<i64>,
    pub user_id: Option<i64>,
    pub category_id: Option<i64>,
    pub type_: Option<i64>,
    pub amount: Option<RawNumber>,
    pub balance: Option<RawNumber>,
    pub date: Option<String>,
    pub recipient_type: Option<i64>,
    pub recipient_id: Option<i64>,
    pub binding_type: Option<i64>,
    pub binding_id: Option<i64>,
    pub comment: Option<String>,
    pub account_name: Option<String>,
    pub category_name: Option<String>,
    pub currency_symbol: Option<String>,
    pub agreement_date: Option<String>,
    pub supplier_name: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for FinanceTransaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("FinanceTransaction")
            .field("transaction_id", &self.transaction_id)
            .field("account_id", &self.account_id)
            .field("user_id", &self.user_id)
            .field("category_id", &self.category_id)
            .field("type_", &self.type_)
            .field("amount", &self.amount)
            .field("balance", &self.balance)
            .field("date", &self.date)
            .field("recipient_type", &self.recipient_type)
            .field("recipient_id", &self.recipient_id)
            .field("binding_type", &self.binding_type)
            .field("binding_id", &self.binding_id)
            .field("comment", &self.comment.as_ref().map(|_| "<redacted>"))
            .field("account_name", &self.account_name)
            .field("category_name", &self.category_name)
            .field("currency_symbol", &self.currency_symbol)
            .field("agreement_date", &self.agreement_date)
            .field("supplier_name", &self.supplier_name)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_finance_transaction(value: &Value) -> Result<FinanceTransaction, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("finance transaction is not an object"));
    };
    let Some(transaction_id) = obj.get("transaction_id").and_then(int_like) else {
        return Err(invalid(
            "finance transaction missing numeric transaction_id",
        ));
    };
    const KNOWN: &[&str] = &[
        "transaction_id",
        "account_id",
        "user_id",
        "category_id",
        "type",
        "amount",
        "balance",
        "date",
        "recipient_type",
        "recipient_id",
        "binding_type",
        "binding_id",
        "comment",
        "account_name",
        "category_name",
        "category_nam",
        "currency_symbol",
        "agreement_date",
        "supplier_name",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(FinanceTransaction {
        transaction_id,
        account_id: opt_int(obj, "account_id")?,
        user_id: opt_int(obj, "user_id")?,
        category_id: opt_int(obj, "category_id")?,
        type_: opt_int(obj, "type")?,
        amount: opt_raw_number(obj, "amount")?,
        balance: opt_raw_number(obj, "balance")?,
        date: opt_str(obj, "date"),
        recipient_type: opt_int(obj, "recipient_type")?,
        recipient_id: opt_int(obj, "recipient_id")?,
        binding_type: opt_int(obj, "binding_type")?,
        binding_id: opt_int(obj, "binding_id")?,
        comment: opt_str(obj, "comment"),
        account_name: opt_str(obj, "account_name"),
        category_name: opt_str(obj, "category_name").or_else(|| opt_str(obj, "category_nam")),
        currency_symbol: opt_str(obj, "currency_symbol"),
        agreement_date: opt_str(obj, "agreement_date"),
        supplier_name: opt_str(obj, "supplier_name"),
        extra,
    })
}

pub fn parse_response_number_id(
    envelope: &Value,
    operation: &'static str,
) -> Result<i64, PosterError> {
    envelope
        .get("response")
        .and_then(int_like)
        .ok_or(PosterError::OutcomeUnknown { operation })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetAccountsParams {
    pub type_: Option<i64>,
}

impl GetAccountsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(type_) = self.type_ {
            pairs.push(("type".to_string(), type_.to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetAccountParams {
    pub account_id: i64,
    pub type_: Option<i64>,
}

impl GetAccountParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(type_) = self.type_ {
            pairs.push(("type".to_string(), type_.to_string()));
        }
        pairs.push(("account_id".to_string(), self.account_id.to_string()));
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateAccountParams {
    pub account_name: String,
    pub type_: i64,
    pub balance_start: Option<RawNumber>,
    pub currency_id: i64,
}

impl CreateAccountParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "account_name".to_string(),
            Value::String(self.account_name.clone()),
        );
        map.insert("type".to_string(), Value::from(self.type_));
        put_raw_number(&mut map, "balance_start", &self.balance_start);
        map.insert("currency_id".to_string(), Value::from(self.currency_id));
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateAccountParams {
    pub account_id: i64,
    pub account_name: Option<String>,
    pub type_: Option<i64>,
    pub balance_start: Option<RawNumber>,
    pub currency_id: Option<i64>,
}

impl UpdateAccountParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("account_id".to_string(), Value::from(self.account_id));
        put_str(&mut map, "account_name", &self.account_name);
        put_int(&mut map, "type", &self.type_);
        put_raw_number(&mut map, "balance_start", &self.balance_start);
        put_int(&mut map, "currency_id", &self.currency_id);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetFinanceCategoriesParams;

impl GetFinanceCategoriesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateFinanceCategoryParams {
    pub category_name: String,
    pub category_parent: Option<i64>,
    pub operations_in: Option<i64>,
    pub operations_out: Option<i64>,
    pub visible_pnl: Option<i64>,
    pub pnl_group: Option<i64>,
}

impl CreateFinanceCategoryParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "category_name".to_string(),
            Value::String(self.category_name.clone()),
        );
        put_int(&mut map, "category_parent", &self.category_parent);
        put_int(&mut map, "operations_in", &self.operations_in);
        put_int(&mut map, "operations_out", &self.operations_out);
        put_int(&mut map, "visible_pnl", &self.visible_pnl);
        put_int(&mut map, "pnl_group", &self.pnl_group);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateFinanceCategoryParams {
    pub category_id: i64,
    pub category_name: String,
    pub category_parent: Option<i64>,
    pub operations_in: Option<i64>,
    pub operations_out: Option<i64>,
    pub visible_pnl: Option<i64>,
    pub pnl_group: Option<i64>,
}

impl UpdateFinanceCategoryParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("category_id".to_string(), Value::from(self.category_id));
        map.insert(
            "category_name".to_string(),
            Value::String(self.category_name.clone()),
        );
        put_int(&mut map, "category_parent", &self.category_parent);
        put_int(&mut map, "operations_in", &self.operations_in);
        put_int(&mut map, "operations_out", &self.operations_out);
        put_int(&mut map, "visible_pnl", &self.visible_pnl);
        put_int(&mut map, "pnl_group", &self.pnl_group);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetReportParams {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub account_id: Option<i64>,
    pub period: Option<String>,
}

impl GetReportParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(date_from) = &self.date_from {
            pairs.push(("dateFrom".to_string(), date_from.clone()));
        }
        if let Some(date_to) = &self.date_to {
            pairs.push(("dateTo".to_string(), date_to.clone()));
        }
        if let Some(account_id) = self.account_id {
            pairs.push(("account_id".to_string(), account_id.to_string()));
        }
        if let Some(period) = &self.period {
            pairs.push(("period".to_string(), period.clone()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct FinanceAccount {
    pub account_id: i64,
    pub name: Option<String>,
    pub type_: Option<i64>,
    pub balance: Option<RawNumber>,
    pub balance_start: Option<RawNumber>,
    pub percent_acquiring: Option<RawNumber>,
    pub currency_id: Option<i64>,
    pub currency_name: Option<String>,
    pub currency_code: Option<String>,
    pub currency_symbol: Option<String>,
    pub currency_code_iso: Option<String>,
    pub spots: Option<Vec<Value>>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for FinanceAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("FinanceAccount")
            .field("account_id", &self.account_id)
            .field("name", &self.name.as_ref().map(|_| "<redacted>"))
            .field("type_", &self.type_)
            .field("balance", &self.balance)
            .field("balance_start", &self.balance_start)
            .field("percent_acquiring", &self.percent_acquiring)
            .field("currency_id", &self.currency_id)
            .field("currency_name", &self.currency_name)
            .field("currency_code", &self.currency_code)
            .field("currency_symbol", &self.currency_symbol)
            .field("currency_code_iso", &self.currency_code_iso)
            .field("spots_len", &self.spots.as_ref().map(Vec::len))
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_finance_account(value: &Value) -> Result<FinanceAccount, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("finance account is not an object"));
    };
    let Some(account_id) = obj.get("account_id").and_then(int_like) else {
        return Err(invalid("finance account missing numeric account_id"));
    };
    const KNOWN: &[&str] = &[
        "account_id",
        "name",
        "type",
        "balance",
        "balance_start",
        "percent_acquiring",
        "currency_id",
        "currency_name",
        "currency_code",
        "currency_symbol",
        "currency_code_iso",
        "spots",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(FinanceAccount {
        account_id,
        name: opt_str(obj, "name"),
        type_: opt_int(obj, "type")?,
        balance: opt_raw_number(obj, "balance")?,
        balance_start: opt_raw_number(obj, "balance_start")?,
        percent_acquiring: opt_raw_number(obj, "percent_acquiring")?,
        currency_id: opt_int(obj, "currency_id")?,
        currency_name: opt_str(obj, "currency_name"),
        currency_code: opt_str(obj, "currency_code"),
        currency_symbol: opt_str(obj, "currency_symbol"),
        currency_code_iso: opt_str(obj, "currency_code_iso"),
        spots: opt_raw_array(obj, "spots")?,
        extra,
    })
}

#[derive(Clone, PartialEq)]
pub struct FinanceCategory {
    pub category_id: i64,
    pub name: Option<String>,
    pub parent_id: Option<i64>,
    pub operations: Option<i64>,
    pub action: Option<i64>,
    pub visible_pnl: Option<i64>,
    pub pnl_group: Option<i64>,
    pub deleted: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for FinanceCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("FinanceCategory")
            .field("category_id", &self.category_id)
            .field("name", &self.name.as_ref().map(|_| "<redacted>"))
            .field("parent_id", &self.parent_id)
            .field("operations", &self.operations)
            .field("action", &self.action)
            .field("visible_pnl", &self.visible_pnl)
            .field("pnl_group", &self.pnl_group)
            .field("deleted", &self.deleted)
            .field("extra_len", &extra_len)
            .finish()
    }
}

fn opt_operations(obj: &Map<String, Value>) -> Result<Option<i64>, PosterError> {
    let invalid = |key: &str| PosterError::InvalidResponse {
        reason: format!("{key} is present but not an integer"),
    };
    match (obj.get("operations"), obj.get("operation")) {
        (Some(v), _) if !v.is_null() => int_like(v).map(Some).ok_or_else(|| invalid("operations")),
        (_, Some(v)) if !v.is_null() => int_like(v).map(Some).ok_or_else(|| invalid("operation")),
        _ => Ok(None),
    }
}

pub fn parse_finance_category(value: &Value) -> Result<FinanceCategory, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("finance category is not an object"));
    };
    let Some(category_id) = obj.get("category_id").and_then(int_like) else {
        return Err(invalid("finance category missing numeric category_id"));
    };
    const KNOWN: &[&str] = &[
        "category_id",
        "name",
        "parent_id",
        "operations",
        "operation",
        "action",
        "visible_pnl",
        "pnl_group",
        "delete",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(FinanceCategory {
        category_id,
        name: opt_str(obj, "name"),
        parent_id: opt_int(obj, "parent_id")?,
        operations: opt_operations(obj)?,
        action: opt_int(obj, "action")?,
        visible_pnl: opt_int(obj, "visible_pnl")?,
        pnl_group: opt_int(obj, "pnl_group")?,
        deleted: opt_int(obj, "delete")?,
        extra,
    })
}

#[derive(Clone, PartialEq)]
pub struct ReportPeriod {
    pub title: Option<String>,
    pub start: Option<i64>,
    pub end: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for ReportPeriod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("ReportPeriod")
            .field("title", &self.title)
            .field("start", &self.start)
            .field("end", &self.end)
            .field("extra_len", &extra_len)
            .finish()
    }
}

fn parse_report_period(value: &Value) -> Result<ReportPeriod, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("report period is not an object"));
    };
    const KNOWN: &[&str] = &["title", "start", "end"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(ReportPeriod {
        title: opt_str(obj, "title"),
        start: opt_int(obj, "start")?,
        end: opt_int(obj, "end")?,
        extra,
    })
}

#[derive(Clone, PartialEq)]
pub struct FinanceReportCategory {
    pub category_id: i64,
    pub name: Option<String>,
    pub parent_id: Option<i64>,
    pub operations: Option<i64>,
    pub action: Option<i64>,
    pub deleted: Option<i64>,
    pub left: Option<i64>,
    pub right: Option<i64>,
    pub level: Option<i64>,
    pub visible_pnl: Option<i64>,
    pub pnl_group: Option<i64>,
    pub currency_symbol: Option<String>,
    pub amounts: Option<Value>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for FinanceReportCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("FinanceReportCategory")
            .field("category_id", &self.category_id)
            .field("name", &self.name.as_ref().map(|_| "<redacted>"))
            .field("parent_id", &self.parent_id)
            .field("operations", &self.operations)
            .field("action", &self.action)
            .field("deleted", &self.deleted)
            .field("left", &self.left)
            .field("right", &self.right)
            .field("level", &self.level)
            .field("visible_pnl", &self.visible_pnl)
            .field("pnl_group", &self.pnl_group)
            .field("currency_symbol", &self.currency_symbol)
            .field("amounts", &self.amounts)
            .field("extra_len", &extra_len)
            .finish()
    }
}

fn parse_finance_report_category(
    value: &Value,
    key: &str,
) -> Result<FinanceReportCategory, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("finance report category is not an object"));
    };
    let Some(category_id) = obj
        .get("category_id")
        .and_then(int_like)
        .or_else(|| int_like(&Value::String(key.to_string())))
    else {
        return Err(invalid(
            "finance report category missing numeric category_id",
        ));
    };
    const KNOWN: &[&str] = &[
        "category_id",
        "name",
        "parent_id",
        "operations",
        "operation",
        "action",
        "delete",
        "left",
        "right",
        "level",
        "visible_pnl",
        "pnl_group",
        "currency_symbol",
        "amounts",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(FinanceReportCategory {
        category_id,
        name: opt_str(obj, "name"),
        parent_id: opt_int(obj, "parent_id")?,
        operations: opt_operations(obj)?,
        action: opt_int(obj, "action")?,
        deleted: opt_int(obj, "delete")?,
        left: opt_int(obj, "left")?,
        right: opt_int(obj, "right")?,
        level: opt_int(obj, "level")?,
        visible_pnl: opt_int(obj, "visible_pnl")?,
        pnl_group: opt_int(obj, "pnl_group")?,
        currency_symbol: opt_str(obj, "currency_symbol"),
        amounts: obj.get("amounts").filter(|v| !v.is_null()).cloned(),
        extra,
    })
}

#[derive(Clone, PartialEq)]
pub struct FinanceReport {
    pub periods: Vec<ReportPeriod>,
    pub categories: BTreeMap<String, FinanceReportCategory>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for FinanceReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("FinanceReport")
            .field("periods_len", &self.periods.len())
            .field("categories_len", &self.categories.len())
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_finance_report(value: &Value) -> Result<FinanceReport, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("finance report is not an object"));
    };
    let Some(period_items) = obj.get("periods").and_then(Value::as_array) else {
        return Err(invalid("finance report missing periods array"));
    };
    let Some(category_obj) = obj.get("categories").and_then(Value::as_object) else {
        return Err(invalid("finance report missing categories object"));
    };
    const KNOWN: &[&str] = &["periods", "categories"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    let periods = period_items
        .iter()
        .map(parse_report_period)
        .collect::<Result<_, _>>()?;
    let mut categories = BTreeMap::new();
    for (key, entry) in category_obj {
        categories.insert(key.clone(), parse_finance_report_category(entry, key)?);
    }
    Ok(FinanceReport {
        periods,
        categories,
        extra,
    })
}

pub fn parse_response_bare_id(
    envelope: &Value,
    operation: &'static str,
) -> Result<i64, PosterError> {
    envelope
        .get("response")
        .and_then(int_like)
        .ok_or(PosterError::OutcomeUnknown { operation })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetTaxesParams;

impl GetTaxesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetTaxParams {
    pub tax_id: i64,
}

impl GetTaxParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        vec![("tax_id".to_string(), self.tax_id.to_string())]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateTaxParams {
    pub name: String,
    pub value: RawNumber,
    pub type_: i64,
    pub fiscal: Option<i64>,
    pub fiscal_program: Option<RawNumber>,
}

impl CreateTaxParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("name".to_string(), Value::String(self.name.clone()));
        map.insert("value".to_string(), raw_number_value(&self.value));
        map.insert("type".to_string(), Value::from(self.type_));
        put_int(&mut map, "fiscal", &self.fiscal);
        put_raw_number(&mut map, "fiscal_program", &self.fiscal_program);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateTaxParams {
    pub tax_id: i64,
    pub name: String,
    pub value: RawNumber,
    pub type_: i64,
    pub fiscal: Option<i64>,
    pub fiscal_program: Option<RawNumber>,
}

impl UpdateTaxParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("tax_id".to_string(), Value::from(self.tax_id));
        map.insert("name".to_string(), Value::String(self.name.clone()));
        map.insert("value".to_string(), raw_number_value(&self.value));
        map.insert("type".to_string(), Value::from(self.type_));
        put_int(&mut map, "fiscal", &self.fiscal);
        put_raw_number(&mut map, "fiscal_program", &self.fiscal_program);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemoveTaxParams {
    pub tax_id: i64,
}

impl RemoveTaxParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("tax_id".to_string(), Value::from(self.tax_id));
        Value::Object(map)
    }
}

#[derive(Clone, PartialEq)]
pub struct FinanceTax {
    pub tax_id: i64,
    pub country: Option<String>,
    pub tax_name: Option<String>,
    pub tax_value: Option<RawNumber>,
    pub type_: Option<i64>,
    pub fiscal: Option<i64>,
    pub fiscal_program: Option<i64>,
    pub fixed: Option<i64>,
    pub item_type: Option<i64>,
    pub deleted: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for FinanceTax {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("FinanceTax")
            .field("tax_id", &self.tax_id)
            .field("country", &self.country)
            .field("tax_name", &self.tax_name.as_ref().map(|_| "<redacted>"))
            .field("tax_value", &self.tax_value)
            .field("type_", &self.type_)
            .field("fiscal", &self.fiscal)
            .field("fiscal_program", &self.fiscal_program)
            .field("fixed", &self.fixed)
            .field("item_type", &self.item_type)
            .field("deleted", &self.deleted)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_finance_tax(value: &Value) -> Result<FinanceTax, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("finance tax is not an object"));
    };
    let Some(tax_id) = obj.get("tax_id").and_then(int_like) else {
        return Err(invalid("finance tax missing numeric tax_id"));
    };
    const KNOWN: &[&str] = &[
        "tax_id",
        "country",
        "tax_name",
        "tax_value",
        "type",
        "fiscal",
        "fiscal_program",
        "fixed",
        "item_type",
        "delete",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(FinanceTax {
        tax_id,
        country: opt_str(obj, "country"),
        tax_name: opt_str(obj, "tax_name"),
        tax_value: opt_raw_number(obj, "tax_value")?,
        type_: opt_int(obj, "type")?,
        fiscal: opt_int(obj, "fiscal")?,
        fiscal_program: opt_int(obj, "fiscal_program")?,
        fixed: opt_int(obj, "fixed")?,
        item_type: opt_int(obj, "item_type")?,
        deleted: opt_int(obj, "delete")?,
        extra,
    })
}

#[cfg(test)]
mod tests;
