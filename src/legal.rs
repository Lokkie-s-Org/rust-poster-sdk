use serde_json::{Map, Value};

use crate::route::rest_v2_path;

pub fn legal_entities_path() -> String {
    rest_v2_path("legal-entities")
}

pub fn legal_entity_by_code_path(code: &str) -> String {
    format!("{}/code/{code}", legal_entities_path())
}

pub fn legal_entity_spot_taxes_path(code: &str, spot_id: i64) -> String {
    format!("{}/spots/{spot_id}", legal_entity_by_code_path(code))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetLegalEntitiesParams {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

impl GetLegalEntitiesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(page) = self.page {
            pairs.push(("page".to_string(), page.to_string()));
        }
        if let Some(per_page) = self.per_page {
            pairs.push(("perPage".to_string(), per_page.to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegalEntity {
    pub id: Option<i64>,
    pub code: Option<String>,
    pub name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LegalEntitiesPagination {
    pub total: Option<i64>,
    pub per_page: Option<i64>,
    pub current_page: Option<i64>,
    pub total_pages: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LegalEntitiesPage {
    pub data: Vec<LegalEntity>,
    pub pagination: LegalEntitiesPagination,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateLegalEntityParams {
    pub code: String,
    pub name: String,
}

impl CreateLegalEntityParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("code".to_string(), Value::String(self.code.clone()));
        map.insert("name".to_string(), Value::String(self.name.clone()));
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateLegalEntityParams {
    pub code: String,
    pub name: String,
}

impl UpdateLegalEntityParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("name".to_string(), Value::String(self.name.clone()));
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetLegalEntitySpotTaxesParams {
    pub code: String,
    pub spot_id: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegalEntitySpotTaxes {
    pub id: Option<i64>,
    pub taxes: Vec<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateLegalEntitySpotTaxesParams {
    pub code: String,
    pub spot_id: i64,
    pub taxes: Vec<i64>,
}

impl UpdateLegalEntitySpotTaxesParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "taxes".to_string(),
            Value::Array(self.taxes.iter().map(|t| Value::from(*t)).collect()),
        );
        Value::Object(map)
    }
}

#[cfg(test)]
mod tests;
