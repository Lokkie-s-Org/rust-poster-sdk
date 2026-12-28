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

fn put_percent_acquiring(map: &mut Map<String, Value>, value: &Option<BTreeMap<String, Value>>) {
    if let Some(value) = value {
        let mut inner = Map::new();
        for (k, v) in value {
            inner.insert(k.clone(), v.clone());
        }
        map.insert("percent_acquiring".to_string(), Value::Object(inner));
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct GetAllSettingsParams;

impl GetAllSettingsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, PartialEq)]
pub struct AccountSettings {
    pub company_id: Option<String>,
    pub fiz_adress_city: Option<String>,
    pub fiz_adress_phone: Option<String>,
    pub uses_tables: Option<RawNumber>,
    pub uses_cash_shifts: Option<RawNumber>,
    pub uses_taxes: Option<RawNumber>,
    pub uses_multiprice: Option<RawNumber>,
    pub tip_amount: Option<RawNumber>,
    pub tip_tax_id: Option<RawNumber>,
    pub uses_manufacturing: Option<RawNumber>,
    pub uses_quick_waiter: Option<RawNumber>,
    pub company_name: Option<String>,
    pub company_type: Option<RawNumber>,
    pub timezones: Option<String>,
    pub logo: Option<String>,
    pub lang: Option<String>,
    pub pos_phone: Option<String>,
    pub analytics_plus_time: Option<String>,
    pub uses_fiscality: Option<RawNumber>,
    pub print_fiscal_by_default: Option<RawNumber>,
    pub delivery_tax_id: Option<RawNumber>,
    pub currency: Option<Value>,
    pub uses_bookkeeping: Option<RawNumber>,
    pub email: Option<String>,
    pub name: Option<String>,
    pub country: Option<String>,
    pub uses_processing_status_delivery: Option<RawNumber>,
    pub uses_service_mode_dine_in: Option<RawNumber>,
    pub uses_service_mode_takeaway: Option<RawNumber>,
    pub uses_service_mode_delivery: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for AccountSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("AccountSettings")
            .field("company_id", &redacted(&self.company_id))
            .field("fiz_adress_city", &redacted(&self.fiz_adress_city))
            .field("fiz_adress_phone", &redacted(&self.fiz_adress_phone))
            .field("uses_tables", &self.uses_tables)
            .field("uses_cash_shifts", &self.uses_cash_shifts)
            .field("uses_taxes", &self.uses_taxes)
            .field("uses_multiprice", &self.uses_multiprice)
            .field("tip_amount", &self.tip_amount)
            .field("tip_tax_id", &self.tip_tax_id)
            .field("uses_manufacturing", &self.uses_manufacturing)
            .field("uses_quick_waiter", &self.uses_quick_waiter)
            .field("company_name", &redacted(&self.company_name))
            .field("company_type", &self.company_type)
            .field("timezones", &redacted(&self.timezones))
            .field("logo", &redacted(&self.logo))
            .field("lang", &self.lang)
            .field("pos_phone", &redacted(&self.pos_phone))
            .field("analytics_plus_time", &self.analytics_plus_time)
            .field("uses_fiscality", &self.uses_fiscality)
            .field("print_fiscal_by_default", &self.print_fiscal_by_default)
            .field("delivery_tax_id", &self.delivery_tax_id)
            .field("currency", &self.currency)
            .field("uses_bookkeeping", &self.uses_bookkeeping)
            .field("email", &redacted(&self.email))
            .field("name", &redacted(&self.name))
            .field("country", &self.country)
            .field(
                "uses_processing_status_delivery",
                &self.uses_processing_status_delivery,
            )
            .field("uses_service_mode_dine_in", &self.uses_service_mode_dine_in)
            .field(
                "uses_service_mode_takeaway",
                &self.uses_service_mode_takeaway,
            )
            .field(
                "uses_service_mode_delivery",
                &self.uses_service_mode_delivery,
            )
            .field("extra_len", &extra_len)
            .finish()
    }
}

const ACCOUNT_SETTINGS_KNOWN: &[&str] = &[
    "COMPANY_ID",
    "FIZ_ADRESS_CITY",
    "FIZ_ADRESS_PHONE",
    "uses_tables",
    "uses_cash_shifts",
    "uses_taxes",
    "uses_multiprice",
    "tip_amount",
    "tip_tax_id",
    "uses_manufacturing",
    "uses_quick_waiter",
    "company_name",
    "company_type",
    "timezones",
    "logo",
    "lang",
    "pos_phone",
    "analytics_plus_time",
    "uses_fiscality",
    "print_fiscal_by_default",
    "delivery_tax_id",
    "currency",
    "uses_bookkeeping",
    "email",
    "name",
    "country",
    "uses_processing_status_delivery",
    "uses_service_mode_dine_in",
    "uses_service_mode_takeaway",
    "uses_service_mode_delivery",
];

pub fn parse_account_settings(value: &Value) -> Result<AccountSettings, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("account settings is not an object"));
    };
    Ok(AccountSettings {
        company_id: opt_str(obj, "COMPANY_ID"),
        fiz_adress_city: opt_str(obj, "FIZ_ADRESS_CITY"),
        fiz_adress_phone: opt_str(obj, "FIZ_ADRESS_PHONE"),
        uses_tables: opt_raw_number(obj, "uses_tables")?,
        uses_cash_shifts: opt_raw_number(obj, "uses_cash_shifts")?,
        uses_taxes: opt_raw_number(obj, "uses_taxes")?,
        uses_multiprice: opt_raw_number(obj, "uses_multiprice")?,
        tip_amount: opt_raw_number(obj, "tip_amount")?,
        tip_tax_id: opt_raw_number(obj, "tip_tax_id")?,
        uses_manufacturing: opt_raw_number(obj, "uses_manufacturing")?,
        uses_quick_waiter: opt_raw_number(obj, "uses_quick_waiter")?,
        company_name: opt_str(obj, "company_name"),
        company_type: opt_raw_number(obj, "company_type")?,
        timezones: opt_str(obj, "timezones"),
        logo: opt_str(obj, "logo"),
        lang: opt_str(obj, "lang"),
        pos_phone: opt_str(obj, "pos_phone"),
        analytics_plus_time: opt_str(obj, "analytics_plus_time"),
        uses_fiscality: opt_raw_number(obj, "uses_fiscality")?,
        print_fiscal_by_default: opt_raw_number(obj, "print_fiscal_by_default")?,
        delivery_tax_id: opt_raw_number(obj, "delivery_tax_id")?,
        currency: opt_value(obj, "currency"),
        uses_bookkeeping: opt_raw_number(obj, "uses_bookkeeping")?,
        email: opt_str(obj, "email"),
        name: opt_str(obj, "name"),
        country: opt_str(obj, "country"),
        uses_processing_status_delivery: opt_raw_number(obj, "uses_processing_status_delivery")?,
        uses_service_mode_dine_in: opt_raw_number(obj, "uses_service_mode_dine_in")?,
        uses_service_mode_takeaway: opt_raw_number(obj, "uses_service_mode_takeaway")?,
        uses_service_mode_delivery: opt_raw_number(obj, "uses_service_mode_delivery")?,
        extra: collect_extra(obj, ACCOUNT_SETTINGS_KNOWN),
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetOrderSourcesParams;

impl GetOrderSourcesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetOrderSourceParams {
    pub id: i64,
}

impl GetOrderSourceParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        vec![("id".to_string(), self.id.to_string())]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderSource {
    pub id: Option<i64>,
    pub name: Option<String>,
    pub visible: Option<i64>,
    pub type_: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_order_source(value: &Value) -> Result<OrderSource, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("order source is not an object"));
    };
    const KNOWN: &[&str] = &["id", "name", "visible", "type"];
    Ok(OrderSource {
        id: opt_int(obj, "id")?,
        name: opt_str(obj, "name"),
        visible: opt_int(obj, "visible")?,
        type_: opt_int(obj, "type")?,
        extra: collect_extra(obj, KNOWN),
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetPaymentMethodsParams {
    pub money_type: Option<i64>,
    pub payment_type: Option<i64>,
}

impl GetPaymentMethodsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(money_type) = self.money_type {
            pairs.push(("money_type".to_string(), money_type.to_string()));
        }
        if let Some(payment_type) = self.payment_type {
            pairs.push(("payment_type".to_string(), payment_type.to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetPaymentMethodParams {
    pub payment_method_id: i64,
}

impl GetPaymentMethodParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        vec![(
            "payment_method_id".to_string(),
            self.payment_method_id.to_string(),
        )]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PercentAcquiring {
    pub spot_id: Option<i64>,
    pub percent_acquiring: Option<RawNumber>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_percent_acquiring(value: &Value) -> Result<PercentAcquiring, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("percent acquiring entry is not an object"));
    };
    const KNOWN: &[&str] = &["spot_id", "percent_acquiring"];
    Ok(PercentAcquiring {
        spot_id: opt_int(obj, "spot_id")?,
        percent_acquiring: opt_raw_number(obj, "percent_acquiring")?,
        extra: collect_extra(obj, KNOWN),
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaymentMethod {
    pub payment_method_id: Option<i64>,
    pub title: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub money_type: Option<i64>,
    pub payment_type: Option<i64>,
    pub is_active: Option<i64>,
    pub percents_acquiring: Option<Vec<PercentAcquiring>>,
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_payment_method(value: &Value) -> Result<PaymentMethod, PosterError> {
    let Some(obj) = value.as_object() else {
        return Err(invalid("payment method is not an object"));
    };
    const KNOWN: &[&str] = &[
        "payment_method_id",
        "title",
        "icon",
        "color",
        "money_type",
        "payment_type",
        "is_active",
        "percents_acquiring",
    ];
    let percents_acquiring = match obj.get("percents_acquiring") {
        None => None,
        Some(v) if v.is_null() => None,
        Some(Value::Array(items)) => Some(
            items
                .iter()
                .map(parse_percent_acquiring)
                .collect::<Result<_, _>>()?,
        ),
        Some(_) => return Err(invalid("percents_acquiring is present but not an array")),
    };
    Ok(PaymentMethod {
        payment_method_id: opt_int(obj, "payment_method_id")?,
        title: opt_str(obj, "title"),
        icon: opt_str(obj, "icon"),
        color: opt_str(obj, "color"),
        money_type: opt_int(obj, "money_type")?,
        payment_type: opt_int(obj, "payment_type")?,
        is_active: opt_int(obj, "is_active")?,
        percents_acquiring,
        extra: collect_extra(obj, KNOWN),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreatePaymentMethodParams {
    pub title: String,
    pub money_type: i64,
    pub color: Option<String>,
    pub is_active: Option<i64>,
    pub percent_acquiring: Option<BTreeMap<String, Value>>,
}

impl CreatePaymentMethodParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("title".to_string(), Value::String(self.title.clone()));
        map.insert("money_type".to_string(), Value::from(self.money_type));
        put_str(&mut map, "color", &self.color);
        put_int(&mut map, "is_active", &self.is_active);
        put_percent_acquiring(&mut map, &self.percent_acquiring);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdatePaymentMethodParams {
    pub payment_method_id: i64,
    pub title: Option<String>,
    pub money_type: Option<i64>,
    pub color: Option<String>,
    pub is_active: Option<i64>,
    pub percent_acquiring: Option<BTreeMap<String, Value>>,
}

impl UpdatePaymentMethodParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "payment_method_id".to_string(),
            Value::from(self.payment_method_id),
        );
        put_str(&mut map, "title", &self.title);
        put_int(&mut map, "money_type", &self.money_type);
        put_str(&mut map, "color", &self.color);
        put_int(&mut map, "is_active", &self.is_active);
        put_percent_acquiring(&mut map, &self.percent_acquiring);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovePaymentMethodParams {
    pub payment_method_id: i64,
}

impl RemovePaymentMethodParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "payment_method_id".to_string(),
            Value::from(self.payment_method_id),
        );
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangeSettingsParams {
    pub uses_taxes: Option<i64>,
    pub uses_cash_shifts: Option<i64>,
    pub uses_fiscality: Option<i64>,
    pub print_fiscal_by_default: Option<i64>,
    pub timezones: Option<String>,
}

impl ChangeSettingsParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "uses_taxes", &self.uses_taxes);
        put_int(&mut map, "uses_cash_shifts", &self.uses_cash_shifts);
        put_int(&mut map, "uses_fiscality", &self.uses_fiscality);
        put_int(
            &mut map,
            "print_fiscal_by_default",
            &self.print_fiscal_by_default,
        );
        put_str(&mut map, "timezones", &self.timezones);
        Value::Object(map)
    }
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

pub fn parse_response_bool_ack(
    envelope: &Value,
    operation: &'static str,
) -> Result<bool, PosterError> {
    envelope
        .get("response")
        .and_then(Value::as_bool)
        .ok_or(PosterError::OutcomeUnknown { operation })
}

#[cfg(test)]
mod tests;
