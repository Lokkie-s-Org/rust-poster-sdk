use serde_json::{Map, Value};

use crate::route::rest_v2_path;

pub fn fiscal_printers_path() -> String {
    rest_v2_path("devices/fiscal-printers")
}

pub fn fiscal_printer_by_uid_path(device_uid: &str) -> String {
    format!("{}/{device_uid}", fiscal_printers_path())
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateFiscalPrinterParams {
    pub tablet_id: i64,
    pub assigned: bool,
    pub extras: Value,
    pub custom_name: Option<String>,
    pub legal_entity_code: Option<String>,
    pub online: Option<bool>,
    pub hidden: Option<bool>,
}

impl CreateFiscalPrinterParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("tabletId".to_string(), Value::from(self.tablet_id));
        map.insert("assigned".to_string(), Value::Bool(self.assigned));
        map.insert("extras".to_string(), self.extras.clone());
        if let Some(custom_name) = &self.custom_name {
            map.insert("customName".to_string(), Value::String(custom_name.clone()));
        }
        if let Some(legal_entity_code) = &self.legal_entity_code {
            map.insert(
                "legalEntityCode".to_string(),
                Value::String(legal_entity_code.clone()),
            );
        }
        if let Some(online) = self.online {
            map.insert("online".to_string(), Value::Bool(online));
        }
        if let Some(hidden) = self.hidden {
            map.insert("hidden".to_string(), Value::Bool(hidden));
        }
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateFiscalPrinterParams {
    pub device_uid: String,
    pub custom_name: Option<String>,
    pub online: Option<bool>,
    pub hidden: Option<bool>,
    pub assigned: Option<bool>,
    pub extras: Option<Value>,
    pub tablet_id: Option<i64>,
}

impl UpdateFiscalPrinterParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        if let Some(custom_name) = &self.custom_name {
            map.insert("customName".to_string(), Value::String(custom_name.clone()));
        }
        if let Some(online) = self.online {
            map.insert("online".to_string(), Value::Bool(online));
        }
        if let Some(hidden) = self.hidden {
            map.insert("hidden".to_string(), Value::Bool(hidden));
        }
        if let Some(assigned) = self.assigned {
            map.insert("assigned".to_string(), Value::Bool(assigned));
        }
        if let Some(extras) = &self.extras {
            map.insert("extras".to_string(), extras.clone());
        }
        if let Some(tablet_id) = self.tablet_id {
            map.insert("tabletId".to_string(), Value::from(tablet_id));
        }
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FiscalPrinter {
    pub id: Option<i64>,
    pub device_uid: Option<String>,
    pub custom_name: Option<String>,
    pub device_class: Option<String>,
    pub type_: Option<String>,
    pub online: Option<bool>,
    pub hidden: Option<bool>,
    pub tablet_id: Option<i64>,
    pub assigned: Option<bool>,
    pub legal_entity_code: Option<String>,
    pub application_id: Option<i64>,
    pub extras: Option<Value>,
}

#[cfg(test)]
mod tests;
