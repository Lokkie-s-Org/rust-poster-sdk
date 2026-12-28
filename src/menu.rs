use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::error::PosterError;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetCategoriesParams {
    pub fiscal: Option<i64>,
    pub id_1c: Option<bool>,
}

impl GetCategoriesParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(fiscal) = self.fiscal {
            pairs.push(("fiscal".to_string(), fiscal.to_string()));
        }
        if self.id_1c == Some(true) {
            pairs.push(("id_1c".to_string(), "true".to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct Category {
    pub category_id: i64,
    pub category_name: String,
    pub category_photo: Option<String>,
    pub parent_category: Option<i64>,
    pub category_color: Option<String>,
    pub category_hidden: Option<i64>,
    pub sort_order: Option<i64>,
    pub fiscal: Option<i64>,
    pub nodiscount: Option<i64>,
    pub tax_id: Option<i64>,
    pub left: Option<i64>,
    pub right: Option<i64>,
    pub level: Option<i64>,
    pub category_tag: Option<String>,
    pub id_1c: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for Category {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // String fields (names, URLs, tags) may echo sensitive values;
        // print placeholders. Unknown fields print keys only.
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("Category")
            .field("category_id", &self.category_id)
            .field("category_name", &"<redacted>")
            .field("category_photo", &redacted(&self.category_photo))
            .field("parent_category", &self.parent_category)
            .field("category_color", &redacted(&self.category_color))
            .field("category_hidden", &self.category_hidden)
            .field("sort_order", &self.sort_order)
            .field("fiscal", &self.fiscal)
            .field("nodiscount", &self.nodiscount)
            .field("tax_id", &self.tax_id)
            .field("left", &self.left)
            .field("right", &self.right)
            .field("level", &self.level)
            .field("category_tag", &redacted(&self.category_tag))
            .field("id_1c", &redacted(&self.id_1c))
            .field("extra_len", &extra_len)
            .finish()
    }
}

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

pub fn parse_category(value: &Value) -> Result<Category, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("category item is not an object"));
    };
    let Some(category_id) = obj.get("category_id").and_then(int_like) else {
        return Err(invalid("category missing numeric category_id"));
    };
    let Some(category_name) = obj.get("category_name").and_then(str_like) else {
        return Err(invalid("category missing category_name"));
    };
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        match k.as_str() {
            "category_id" | "category_name" | "category_photo" | "parent_category"
            | "category_color" | "category_hidden" | "sort_order" | "fiscal" | "nodiscount"
            | "tax_id" | "left" | "right" | "level" | "category_tag" | "id_1c" => {}
            _ => {
                extra.insert(k.clone(), v.clone());
            }
        }
    }
    Ok(Category {
        category_id,
        category_name,
        category_photo: opt_str(obj, "category_photo"),
        parent_category: opt_int(obj, "parent_category")?,
        category_color: opt_str(obj, "category_color"),
        category_hidden: opt_int(obj, "category_hidden")?,
        sort_order: opt_int(obj, "sort_order")?,
        fiscal: opt_int(obj, "fiscal")?,
        nodiscount: opt_int(obj, "nodiscount")?,
        tax_id: opt_int(obj, "tax_id")?,
        left: opt_int(obj, "left")?,
        right: opt_int(obj, "right")?,
        level: opt_int(obj, "level")?,
        category_tag: opt_str(obj, "category_tag"),
        id_1c: opt_str(obj, "id_1c"),
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetCategoryParams {
    pub category_id: Option<i64>,
    // Wire name is `1c`; emitted only when true, mirroring `id_1c` above.
    pub one_c: Option<bool>,
}

impl GetCategoryParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(category_id) = self.category_id {
            pairs.push(("category_id".to_string(), category_id.to_string()));
        }
        if self.one_c == Some(true) {
            pairs.push(("1c".to_string(), "true".to_string()));
        }
        pairs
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
pub struct CreateCategoryParams {
    pub category_name: Option<String>,
    pub parent_category: Option<i64>,
    pub category_color: Option<String>,
    pub category_hidden: Option<i64>,
    pub tax_id: Option<i64>,
}

impl CreateCategoryParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_str(&mut map, "category_name", &self.category_name);
        put_int(&mut map, "parent_category", &self.parent_category);
        put_str(&mut map, "category_color", &self.category_color);
        put_int(&mut map, "category_hidden", &self.category_hidden);
        put_int(&mut map, "tax_id", &self.tax_id);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateCategoryParams {
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
    pub parent_category: Option<i64>,
    pub category_color: Option<String>,
    pub category_hidden: Option<i64>,
    pub tax_id: Option<i64>,
}

impl UpdateCategoryParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "category_id", &self.category_id);
        put_str(&mut map, "category_name", &self.category_name);
        put_int(&mut map, "parent_category", &self.parent_category);
        put_str(&mut map, "category_color", &self.category_color);
        put_int(&mut map, "category_hidden", &self.category_hidden);
        put_int(&mut map, "tax_id", &self.tax_id);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoveCategoryParams {
    pub category_id: i64,
}

impl RemoveCategoryParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("category_id".to_string(), Value::from(self.category_id));
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoverCategoryParams {
    // The live API accepts `category_id` here; the docs table names the
    // parameter `category`, but that key was not verified live.
    pub category_id: i64,
    pub parent_category_id: Option<i64>,
}

impl RecoverCategoryParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("category_id".to_string(), Value::from(self.category_id));
        put_int(&mut map, "parent_category_id", &self.parent_category_id);
        Value::Object(map)
    }
}

pub fn parse_response_id(envelope: &Value, operation: &'static str) -> Result<i64, PosterError> {
    envelope
        .get("response")
        .and_then(int_like)
        .ok_or(PosterError::OutcomeUnknown { operation })
}

pub fn parse_response_bool(envelope: &Value, operation: &'static str) -> Result<bool, PosterError> {
    envelope
        .get("response")
        .and_then(Value::as_bool)
        .ok_or(PosterError::OutcomeUnknown { operation })
}

// Scalar-or-per-spot value in minor units. A scalar applies to every spot;
// a map keys amounts by spot id. Values that are neither an integer nor a
// map of integers are kept verbatim instead of being coerced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PerSpotValue {
    Scalar(i64),
    BySpot(BTreeMap<String, i64>),
    Raw(Value),
}

impl PerSpotValue {
    pub fn scalar(value: i64) -> Self {
        Self::Scalar(value)
    }

    pub fn by_spot(amounts: BTreeMap<String, i64>) -> Self {
        Self::BySpot(amounts)
    }

    pub fn to_json(&self) -> Value {
        match self {
            Self::Scalar(v) => Value::from(*v),
            Self::BySpot(amounts) => {
                let mut map = Map::new();
                for (k, v) in amounts {
                    map.insert(k.clone(), Value::from(*v));
                }
                Value::Object(map)
            }
            Self::Raw(v) => v.clone(),
        }
    }
}

fn parse_per_spot(value: &Value) -> PerSpotValue {
    match value {
        Value::Object(obj) => {
            let mut amounts = BTreeMap::new();
            for (k, v) in obj {
                match int_like(v) {
                    Some(n) => {
                        amounts.insert(k.clone(), n);
                    }
                    None => return PerSpotValue::Raw(value.clone()),
                }
            }
            PerSpotValue::BySpot(amounts)
        }
        _ => match int_like(value) {
            Some(n) => PerSpotValue::Scalar(n),
            None => PerSpotValue::Raw(value.clone()),
        },
    }
}

fn opt_per_spot(obj: &Map<String, Value>, key: &str) -> Option<PerSpotValue> {
    match obj.get(key) {
        None => None,
        Some(v) if v.is_null() => None,
        Some(v) => Some(parse_per_spot(v)),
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetProductsParams {
    pub category_id: Option<i64>,
    // Wire name is `type`: "products" or "batchtickets".
    pub type_filter: Option<String>,
}

impl GetProductsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(category_id) = self.category_id {
            pairs.push(("category_id".to_string(), category_id.to_string()));
        }
        if let Some(type_filter) = &self.type_filter {
            pairs.push(("type".to_string(), type_filter.clone()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetProductParams {
    pub product_id: Option<i64>,
}

impl GetProductParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(product_id) = self.product_id {
            pairs.push(("product_id".to_string(), product_id.to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct Product {
    pub product_id: i64,
    pub product_name: String,
    pub barcode: Option<String>,
    pub category_name: Option<String>,
    pub unit: Option<String>,
    pub cost: Option<i64>,
    pub cost_netto: Option<i64>,
    pub fiscal: Option<i64>,
    pub menu_category_id: Option<i64>,
    pub workshop: Option<i64>,
    pub nodiscount: Option<i64>,
    pub photo: Option<String>,
    pub photo_origin: Option<String>,
    pub product_code: Option<String>,
    pub sort_order: Option<i64>,
    pub tax_id: Option<i64>,
    pub product_tax_id: Option<i64>,
    pub product_type: Option<i64>,
    pub weight_flag: Option<i64>,
    pub color: Option<String>,
    pub hidden: Option<i64>,
    pub ingredient_id: Option<i64>,
    pub cooking_time: Option<i64>,
    pub product_production_description: Option<String>,
    pub different_spots_prices: Option<i64>,
    pub out: Option<i64>,
    pub master_id: Option<i64>,
    pub price: Option<PerSpotValue>,
    pub profit: Option<PerSpotValue>,
    pub spots: Option<Vec<Value>>,
    pub sources: Option<Vec<Value>>,
    pub ingredients: Option<Vec<Value>>,
    pub group_modifications: Option<Vec<Value>>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for Product {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("Product")
            .field("product_id", &self.product_id)
            .field("product_name", &"<redacted>")
            .field("barcode", &redacted(&self.barcode))
            .field("category_name", &redacted(&self.category_name))
            .field("unit", &redacted(&self.unit))
            .field("cost", &self.cost)
            .field("cost_netto", &self.cost_netto)
            .field("fiscal", &self.fiscal)
            .field("menu_category_id", &self.menu_category_id)
            .field("workshop", &self.workshop)
            .field("nodiscount", &self.nodiscount)
            .field("photo", &redacted(&self.photo))
            .field("photo_origin", &redacted(&self.photo_origin))
            .field("product_code", &redacted(&self.product_code))
            .field("sort_order", &self.sort_order)
            .field("tax_id", &self.tax_id)
            .field("product_tax_id", &self.product_tax_id)
            .field("product_type", &self.product_type)
            .field("weight_flag", &self.weight_flag)
            .field("color", &redacted(&self.color))
            .field("hidden", &self.hidden)
            .field("ingredient_id", &self.ingredient_id)
            .field("cooking_time", &self.cooking_time)
            .field(
                "product_production_description",
                &redacted(&self.product_production_description),
            )
            .field("different_spots_prices", &self.different_spots_prices)
            .field("out", &self.out)
            .field("master_id", &self.master_id)
            .field("price", &self.price)
            .field("profit", &self.profit)
            .field("spots_len", &self.spots.as_ref().map(Vec::len))
            .field("sources_len", &self.sources.as_ref().map(Vec::len))
            .field("ingredients_len", &self.ingredients.as_ref().map(Vec::len))
            .field(
                "group_modifications_len",
                &self.group_modifications.as_ref().map(Vec::len),
            )
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_product(value: &Value) -> Result<Product, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("product item is not an object"));
    };
    let Some(product_id) = obj.get("product_id").and_then(int_like) else {
        return Err(invalid("product missing numeric product_id"));
    };
    let Some(product_name) = obj.get("product_name").and_then(str_like) else {
        return Err(invalid("product missing product_name"));
    };
    const KNOWN: &[&str] = &[
        "product_id",
        "product_name",
        "barcode",
        "category_name",
        "unit",
        "cost",
        "cost_netto",
        "fiscal",
        "menu_category_id",
        "workshop",
        "nodiscount",
        "photo",
        "photo_origin",
        "product_code",
        "sort_order",
        "tax_id",
        "product_tax_id",
        "type",
        "weight_flag",
        "color",
        "hidden",
        "ingredient_id",
        "cooking_time",
        "product_production_description",
        "different_spots_prices",
        "out",
        "master_id",
        "price",
        "profit",
        "spots",
        "sources",
        "ingredients",
        "group_modifications",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(Product {
        product_id,
        product_name,
        barcode: opt_str(obj, "barcode"),
        category_name: opt_str(obj, "category_name"),
        unit: opt_str(obj, "unit"),
        cost: opt_int(obj, "cost")?,
        cost_netto: opt_int(obj, "cost_netto")?,
        fiscal: opt_int(obj, "fiscal")?,
        menu_category_id: opt_int(obj, "menu_category_id")?,
        workshop: opt_int(obj, "workshop")?,
        nodiscount: opt_int(obj, "nodiscount")?,
        photo: opt_str(obj, "photo"),
        photo_origin: opt_str(obj, "photo_origin"),
        product_code: opt_str(obj, "product_code"),
        sort_order: opt_int(obj, "sort_order")?,
        tax_id: opt_int(obj, "tax_id")?,
        product_tax_id: opt_int(obj, "product_tax_id")?,
        product_type: opt_int(obj, "type")?,
        weight_flag: opt_int(obj, "weight_flag")?,
        color: opt_str(obj, "color"),
        hidden: opt_int(obj, "hidden")?,
        ingredient_id: opt_int(obj, "ingredient_id")?,
        cooking_time: opt_int(obj, "cooking_time")?,
        product_production_description: opt_str(obj, "product_production_description"),
        different_spots_prices: opt_int(obj, "different_spots_prices")?,
        out: opt_int(obj, "out")?,
        master_id: opt_int(obj, "master_id")?,
        price: opt_per_spot(obj, "price"),
        profit: opt_per_spot(obj, "profit"),
        spots: opt_raw_array(obj, "spots")?,
        sources: opt_raw_array(obj, "sources")?,
        ingredients: opt_raw_array(obj, "ingredients")?,
        group_modifications: opt_raw_array(obj, "group_modifications")?,
        extra,
    })
}

fn put_per_spot(map: &mut Map<String, Value>, key: &str, value: &Option<PerSpotValue>) {
    if let Some(value) = value {
        map.insert(key.to_string(), value.to_json());
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateProductParams {
    pub product_name: Option<String>,
    pub menu_category_id: Option<i64>,
    pub workshop: Option<i64>,
    pub weight_flag: Option<i64>,
    pub color: Option<String>,
    pub different_spots_prices: Option<i64>,
    pub modifications: Option<i64>,
    // Required by the server when `modifications` is 1 (docs);
    // encoded verbatim, never enforced client-side.
    pub modificator_name: Option<String>,
    pub barcode: Option<String>,
    pub product_code: Option<String>,
    pub cost: Option<i64>,
    pub price: Option<PerSpotValue>,
    pub visible: Option<PerSpotValue>,
}

impl CreateProductParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_str(&mut map, "product_name", &self.product_name);
        put_int(&mut map, "menu_category_id", &self.menu_category_id);
        put_int(&mut map, "workshop", &self.workshop);
        put_int(&mut map, "weight_flag", &self.weight_flag);
        put_str(&mut map, "color", &self.color);
        put_int(
            &mut map,
            "different_spots_prices",
            &self.different_spots_prices,
        );
        put_int(&mut map, "modifications", &self.modifications);
        put_str(&mut map, "modificator_name", &self.modificator_name);
        put_str(&mut map, "barcode", &self.barcode);
        put_str(&mut map, "product_code", &self.product_code);
        put_int(&mut map, "cost", &self.cost);
        put_per_spot(&mut map, "price", &self.price);
        put_per_spot(&mut map, "visible", &self.visible);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateProductParams {
    // Wire name is `id`, not `product_id`.
    pub id: Option<i64>,
    pub product_name: Option<String>,
    pub menu_category_id: Option<i64>,
    pub workshop: Option<i64>,
    pub weight_flag: Option<i64>,
    pub color: Option<String>,
    pub different_spots_prices: Option<i64>,
    pub modifications: Option<i64>,
    // Required by the server when `modifications` is 1 (docs);
    // encoded verbatim, never enforced client-side.
    pub modificator_id: Option<i64>,
    pub modificator_name: Option<String>,
    pub barcode: Option<String>,
    pub product_code: Option<String>,
    pub cost: Option<i64>,
    pub price: Option<PerSpotValue>,
    pub visible: Option<PerSpotValue>,
}

impl UpdateProductParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "id", &self.id);
        put_str(&mut map, "product_name", &self.product_name);
        put_int(&mut map, "menu_category_id", &self.menu_category_id);
        put_int(&mut map, "workshop", &self.workshop);
        put_int(&mut map, "weight_flag", &self.weight_flag);
        put_str(&mut map, "color", &self.color);
        put_int(
            &mut map,
            "different_spots_prices",
            &self.different_spots_prices,
        );
        put_int(&mut map, "modifications", &self.modifications);
        put_int(&mut map, "modificator_id", &self.modificator_id);
        put_str(&mut map, "modificator_name", &self.modificator_name);
        put_str(&mut map, "barcode", &self.barcode);
        put_str(&mut map, "product_code", &self.product_code);
        put_int(&mut map, "cost", &self.cost);
        put_per_spot(&mut map, "price", &self.price);
        put_per_spot(&mut map, "visible", &self.visible);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoveProductParams {
    pub product_id: i64,
}

impl RemoveProductParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("product_id".to_string(), Value::from(self.product_id));
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoverProductParams {
    pub product_id: i64,
    // The live API accepts `menu_category_id` here; the docs table names
    // the parameter `menu_category`, but that key was not verified live.
    pub menu_category_id: i64,
    pub workshop: Option<i64>,
    pub tax_id: Option<i64>,
}

impl RecoverProductParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("product_id".to_string(), Value::from(self.product_id));
        map.insert(
            "menu_category_id".to_string(),
            Value::from(self.menu_category_id),
        );
        put_int(&mut map, "workshop", &self.workshop);
        put_int(&mut map, "tax_id", &self.tax_id);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DishIngredient {
    pub id: Option<i64>,
    pub type_: Option<i64>,
    pub unit: Option<String>,
    pub weight: Option<i64>,
    pub brutto: Option<i64>,
    pub netto: Option<i64>,
    pub lock: Option<i64>,
    pub clear: Option<i64>,
    pub cook: Option<i64>,
    pub fry: Option<i64>,
    pub stew: Option<i64>,
    pub bake: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl DishIngredient {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "id", &self.id);
        put_int(&mut map, "type", &self.type_);
        put_str(&mut map, "unit", &self.unit);
        put_int(&mut map, "weight", &self.weight);
        put_int(&mut map, "brutto", &self.brutto);
        put_int(&mut map, "netto", &self.netto);
        put_int(&mut map, "lock", &self.lock);
        put_int(&mut map, "clear", &self.clear);
        put_int(&mut map, "cook", &self.cook);
        put_int(&mut map, "fry", &self.fry);
        put_int(&mut map, "stew", &self.stew);
        put_int(&mut map, "bake", &self.bake);
        for (k, v) in &self.extra {
            map.entry(k.clone()).or_insert_with(|| v.clone());
        }
        Value::Object(map)
    }
}

fn put_ingredients(map: &mut Map<String, Value>, key: &str, items: &Option<Vec<DishIngredient>>) {
    if let Some(items) = items {
        map.insert(
            key.to_string(),
            Value::Array(items.iter().map(|i| i.json_body()).collect()),
        );
    }
}

fn put_raw_array(map: &mut Map<String, Value>, key: &str, items: &Option<Vec<Value>>) {
    if let Some(items) = items {
        map.insert(key.to_string(), Value::Array(items.clone()));
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateDishParams {
    pub product_name: Option<String>,
    pub barcode: Option<i64>,
    pub menu_category_id: Option<i64>,
    // The live API accepts `workshop` here; the docs table names the
    // parameter `workshop_id`, but that key was not verified live.
    pub workshop: Option<i64>,
    pub product_color: Option<String>,
    pub weight_flag: Option<i64>,
    pub nodiscount: Option<i64>,
    pub price: Option<PerSpotValue>,
    pub visible: Option<PerSpotValue>,
    pub ingredient: Option<Vec<DishIngredient>>,
    pub modificationgroup: Option<Vec<Value>>,
}

impl CreateDishParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_str(&mut map, "product_name", &self.product_name);
        put_int(&mut map, "barcode", &self.barcode);
        put_int(&mut map, "menu_category_id", &self.menu_category_id);
        put_int(&mut map, "workshop", &self.workshop);
        put_str(&mut map, "product_color", &self.product_color);
        put_int(&mut map, "weight_flag", &self.weight_flag);
        put_int(&mut map, "nodiscount", &self.nodiscount);
        put_per_spot(&mut map, "price", &self.price);
        put_per_spot(&mut map, "visible", &self.visible);
        put_ingredients(&mut map, "ingredient", &self.ingredient);
        put_raw_array(&mut map, "modificationgroup", &self.modificationgroup);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateDishParams {
    pub dish_id: Option<i64>,
    pub product_name: Option<String>,
    pub barcode: Option<i64>,
    pub menu_category_id: Option<i64>,
    pub workshop: Option<i64>,
    pub product_color: Option<String>,
    pub weight_flag: Option<i64>,
    pub nodiscount: Option<i64>,
    pub price: Option<PerSpotValue>,
    pub visible: Option<PerSpotValue>,
    pub ingredient: Option<Vec<DishIngredient>>,
    pub modificationgroup: Option<Vec<Value>>,
}

impl UpdateDishParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "dish_id", &self.dish_id);
        put_str(&mut map, "product_name", &self.product_name);
        put_int(&mut map, "barcode", &self.barcode);
        put_int(&mut map, "menu_category_id", &self.menu_category_id);
        put_int(&mut map, "workshop", &self.workshop);
        put_str(&mut map, "product_color", &self.product_color);
        put_int(&mut map, "weight_flag", &self.weight_flag);
        put_int(&mut map, "nodiscount", &self.nodiscount);
        put_per_spot(&mut map, "price", &self.price);
        put_per_spot(&mut map, "visible", &self.visible);
        put_ingredients(&mut map, "ingredient", &self.ingredient);
        put_raw_array(&mut map, "modificationgroup", &self.modificationgroup);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoveDishParams {
    pub dish_id: i64,
}

impl RemoveDishParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("dish_id".to_string(), Value::from(self.dish_id));
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoverDishParams {
    pub product_id: i64,
    // The live API accepts `menu_category_id` here; the docs table names
    // the parameter `menu_category`, but that key was not verified live.
    pub menu_category_id: i64,
    pub workshop: Option<i64>,
    pub tax_id: Option<i64>,
}

impl RecoverDishParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("product_id".to_string(), Value::from(self.product_id));
        map.insert(
            "menu_category_id".to_string(),
            Value::from(self.menu_category_id),
        );
        put_int(&mut map, "workshop", &self.workshop);
        put_int(&mut map, "tax_id", &self.tax_id);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetPrepacksParams {
    // Wire name is `1c`; emitted only when true.
    pub one_c: Option<bool>,
}

impl GetPrepacksParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if self.one_c == Some(true) {
            pairs.push(("1c".to_string(), "true".to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetPrepackParams {
    pub product_id: Option<i64>,
    // Wire name is `1c`; emitted only when true.
    pub one_c: Option<bool>,
}

impl GetPrepackParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(product_id) = self.product_id {
            pairs.push(("product_id".to_string(), product_id.to_string()));
        }
        if self.one_c == Some(true) {
            pairs.push(("1c".to_string(), "true".to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct Prepack {
    pub product_id: i64,
    pub ingredient_id: Option<i64>,
    pub product_name: String,
    // Food costs in minor units; kept as integers, never floats.
    pub cost: Option<i64>,
    pub cost_netto: Option<i64>,
    pub out: Option<i64>,
    pub unit: Option<String>,
    pub product_production_description: Option<String>,
    pub id_1c: Option<String>,
    pub ingredients: Option<Vec<Value>>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for Prepack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("Prepack")
            .field("product_id", &self.product_id)
            .field("ingredient_id", &self.ingredient_id)
            .field("product_name", &"<redacted>")
            .field("cost", &self.cost)
            .field("cost_netto", &self.cost_netto)
            .field("out", &self.out)
            .field("unit", &redacted(&self.unit))
            .field(
                "product_production_description",
                &redacted(&self.product_production_description),
            )
            .field("id_1c", &redacted(&self.id_1c))
            .field("ingredients_len", &self.ingredients.as_ref().map(Vec::len))
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_prepack(value: &Value) -> Result<Prepack, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("prepack item is not an object"));
    };
    let Some(product_id) = obj.get("product_id").and_then(int_like) else {
        return Err(invalid("prepack missing numeric product_id"));
    };
    let Some(product_name) = obj.get("product_name").and_then(str_like) else {
        return Err(invalid("prepack missing product_name"));
    };
    const KNOWN: &[&str] = &[
        "product_id",
        "ingredient_id",
        "product_name",
        "cost",
        "cost_netto",
        "out",
        "unit",
        "product_production_description",
        "id_1c",
        "ingredients",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(Prepack {
        product_id,
        ingredient_id: opt_int(obj, "ingredient_id")?,
        product_name,
        cost: opt_int(obj, "cost")?,
        cost_netto: opt_int(obj, "cost_netto")?,
        out: opt_int(obj, "out")?,
        unit: opt_str(obj, "unit"),
        product_production_description: opt_str(obj, "product_production_description"),
        id_1c: opt_str(obj, "id_1c"),
        ingredients: opt_raw_array(obj, "ingredients")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PrepackIngredient {
    pub id: Option<i64>,
    pub type_: Option<i64>,
    pub brutto: Option<i64>,
    pub netto: Option<i64>,
    pub lock: Option<i64>,
    pub clear: Option<i64>,
    pub cook: Option<i64>,
    pub fry: Option<i64>,
    pub stew: Option<i64>,
    pub bake: Option<i64>,
}

impl PrepackIngredient {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "id", &self.id);
        put_int(&mut map, "type", &self.type_);
        put_int(&mut map, "brutto", &self.brutto);
        put_int(&mut map, "netto", &self.netto);
        put_int(&mut map, "lock", &self.lock);
        put_int(&mut map, "clear", &self.clear);
        put_int(&mut map, "cook", &self.cook);
        put_int(&mut map, "fry", &self.fry);
        put_int(&mut map, "stew", &self.stew);
        put_int(&mut map, "bake", &self.bake);
        Value::Object(map)
    }
}

fn put_prepack_ingredients(map: &mut Map<String, Value>, items: &Option<Vec<PrepackIngredient>>) {
    if let Some(items) = items {
        map.insert(
            "ingredient".to_string(),
            Value::Array(items.iter().map(|i| i.json_body()).collect()),
        );
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreatePrepackParams {
    pub product_name: Option<String>,
    // Wire key is the singular `ingredient`.
    pub ingredient: Option<Vec<PrepackIngredient>>,
    pub product_production_description: Option<String>,
}

impl CreatePrepackParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_str(&mut map, "product_name", &self.product_name);
        put_prepack_ingredients(&mut map, &self.ingredient);
        put_str(
            &mut map,
            "product_production_description",
            &self.product_production_description,
        );
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdatePrepackParams {
    // Wire name is `prepack_id`, not `product_id`.
    pub prepack_id: Option<i64>,
    pub product_name: Option<String>,
    pub product_production_description: Option<String>,
    // Wire key is the singular `ingredient`.
    pub ingredient: Option<Vec<PrepackIngredient>>,
}

impl UpdatePrepackParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "prepack_id", &self.prepack_id);
        put_str(&mut map, "product_name", &self.product_name);
        put_str(
            &mut map,
            "product_production_description",
            &self.product_production_description,
        );
        put_prepack_ingredients(&mut map, &self.ingredient);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovePrepackParams {
    pub prepack_id: i64,
}

impl RemovePrepackParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("prepack_id".to_string(), Value::from(self.prepack_id));
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetIngredientsParams {
    // Wire name is id_1c for the list operation; emitted only when true.
    pub id_1c: Option<bool>,
}

impl GetIngredientsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if self.id_1c == Some(true) {
            pairs.push(("id_1c".to_string(), "true".to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetIngredientParams {
    pub ingredient_id: Option<i64>,
    // Wire name is 1c; emitted only when true. Without it the live
    // response omits id_1c, delete and hidden.
    pub one_c: Option<bool>,
}

impl GetIngredientParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(ingredient_id) = self.ingredient_id {
            pairs.push(("ingredient_id".to_string(), ingredient_id.to_string()));
        }
        if self.one_c == Some(true) {
            pairs.push(("1c".to_string(), "true".to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct Ingredient {
    pub ingredient_id: i64,
    pub ingredient_name: String,
    pub ingredient_barcode: Option<String>,
    pub category_id: Option<i64>,
    pub ingredient_left: Option<i64>,
    pub limit_value: Option<i64>,
    pub time_notif: Option<String>,
    pub ingredient_unit: Option<String>,
    pub ingredient_weight: Option<i64>,
    pub ingredients_losses_clear: Option<i64>,
    pub ingredients_losses_cook: Option<i64>,
    pub ingredients_losses_fry: Option<i64>,
    pub ingredients_losses_stew: Option<i64>,
    pub ingredients_losses_bake: Option<i64>,
    pub ingredients_type: Option<i64>,
    pub partial_write_off: Option<i64>,
    pub prime_cost: Option<i64>,
    pub prime_cost_netto: Option<i64>,
    pub id_1c: Option<String>,
    pub delete: Option<i64>,
    pub hidden: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for Ingredient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redacted = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        let extra_len = self.extra.len();
        f.debug_struct("Ingredient")
            .field("ingredient_id", &self.ingredient_id)
            .field("ingredient_name", &"<redacted>")
            .field("ingredient_barcode", &redacted(&self.ingredient_barcode))
            .field("category_id", &self.category_id)
            .field("ingredient_left", &self.ingredient_left)
            .field("limit_value", &self.limit_value)
            .field("time_notif", &redacted(&self.time_notif))
            .field("ingredient_unit", &redacted(&self.ingredient_unit))
            .field("ingredient_weight", &self.ingredient_weight)
            .field("ingredients_losses_clear", &self.ingredients_losses_clear)
            .field("ingredients_losses_cook", &self.ingredients_losses_cook)
            .field("ingredients_losses_fry", &self.ingredients_losses_fry)
            .field("ingredients_losses_stew", &self.ingredients_losses_stew)
            .field("ingredients_losses_bake", &self.ingredients_losses_bake)
            .field("ingredients_type", &self.ingredients_type)
            .field("partial_write_off", &self.partial_write_off)
            .field("prime_cost", &self.prime_cost)
            .field("prime_cost_netto", &self.prime_cost_netto)
            .field("id_1c", &redacted(&self.id_1c))
            .field("delete", &self.delete)
            .field("hidden", &self.hidden)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_ingredient(value: &Value) -> Result<Ingredient, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("ingredient item is not an object"));
    };
    let Some(ingredient_id) = obj.get("ingredient_id").and_then(int_like) else {
        return Err(invalid("ingredient missing numeric ingredient_id"));
    };
    let Some(ingredient_name) = obj.get("ingredient_name").and_then(str_like) else {
        return Err(invalid("ingredient missing ingredient_name"));
    };
    const KNOWN: &[&str] = &[
        "ingredient_id",
        "ingredient_name",
        "ingredient_barcode",
        "category_id",
        "ingredient_left",
        "limit_value",
        "time_notif",
        "ingredient_unit",
        "ingredient_weight",
        "ingredients_losses_clear",
        "ingredients_losses_cook",
        "ingredients_losses_fry",
        "ingredients_losses_stew",
        "ingredients_losses_bake",
        "ingredients_type",
        "partial_write_off",
        "prime_cost",
        "prime_cost_netto",
        "id_1c",
        "delete",
        "hidden",
    ];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(Ingredient {
        ingredient_id,
        ingredient_name,
        ingredient_barcode: opt_str(obj, "ingredient_barcode"),
        category_id: opt_int(obj, "category_id")?,
        ingredient_left: opt_int(obj, "ingredient_left")?,
        limit_value: opt_int(obj, "limit_value")?,
        time_notif: opt_str(obj, "time_notif"),
        ingredient_unit: opt_str(obj, "ingredient_unit"),
        ingredient_weight: opt_int(obj, "ingredient_weight")?,
        ingredients_losses_clear: opt_int(obj, "ingredients_losses_clear")?,
        ingredients_losses_cook: opt_int(obj, "ingredients_losses_cook")?,
        ingredients_losses_fry: opt_int(obj, "ingredients_losses_fry")?,
        ingredients_losses_stew: opt_int(obj, "ingredients_losses_stew")?,
        ingredients_losses_bake: opt_int(obj, "ingredients_losses_bake")?,
        ingredients_type: opt_int(obj, "ingredients_type")?,
        partial_write_off: opt_int(obj, "partial_write_off")?,
        prime_cost: opt_int(obj, "prime_cost")?,
        prime_cost_netto: opt_int(obj, "prime_cost_netto")?,
        id_1c: opt_str(obj, "id_1c"),
        delete: opt_int(obj, "delete")?,
        hidden: opt_int(obj, "hidden")?,
        extra,
    })
}

pub fn parse_response_id_array(
    envelope: &Value,
    operation: &'static str,
) -> Result<Vec<i64>, PosterError> {
    let Some(items) = envelope.get("response").and_then(Value::as_array) else {
        return Err(PosterError::OutcomeUnknown { operation });
    };
    let mut ids = Vec::with_capacity(items.len());
    for item in items {
        match int_like(item) {
            Some(id) => ids.push(id),
            None => return Err(PosterError::OutcomeUnknown { operation }),
        }
    }
    Ok(ids)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateIngredientParams {
    pub ingredient_name: Option<String>,
    pub category_id: Option<i64>,
    // Wire name is type.
    pub type_: Option<String>,
    pub ingredient_barcode: Option<String>,
    pub weight_ingredient: Option<i64>,
    pub loss_clear: Option<i64>,
    pub loss_cook: Option<i64>,
    pub loss_fry: Option<i64>,
    pub loss_stew: Option<i64>,
    pub loss_bake: Option<i64>,
    pub partial_write_off: Option<i64>,
}

impl CreateIngredientParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_str(&mut map, "ingredient_name", &self.ingredient_name);
        put_int(&mut map, "category_id", &self.category_id);
        put_str(&mut map, "type", &self.type_);
        put_str(&mut map, "ingredient_barcode", &self.ingredient_barcode);
        put_int(&mut map, "weight_ingredient", &self.weight_ingredient);
        put_int(&mut map, "loss_clear", &self.loss_clear);
        put_int(&mut map, "loss_cook", &self.loss_cook);
        put_int(&mut map, "loss_fry", &self.loss_fry);
        put_int(&mut map, "loss_stew", &self.loss_stew);
        put_int(&mut map, "loss_bake", &self.loss_bake);
        put_int(&mut map, "partial_write_off", &self.partial_write_off);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateIngredientsParams {
    pub ingredients: Vec<CreateIngredientParams>,
}

impl CreateIngredientsParams {
    pub fn json_body(&self) -> Value {
        Value::Array(self.ingredients.iter().map(|i| i.json_body()).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateIngredientParams {
    pub id: Option<i64>,
    pub ingredient_name: Option<String>,
    pub category_id: Option<i64>,
    // Wire name is type.
    pub type_: Option<String>,
    pub ingredient_barcode: Option<String>,
    pub weight_ingredient: Option<i64>,
    pub loss_clear: Option<i64>,
    pub loss_cook: Option<i64>,
    pub loss_fry: Option<i64>,
    pub loss_stew: Option<i64>,
    pub loss_bake: Option<i64>,
    pub partial_write_off: Option<i64>,
}

impl UpdateIngredientParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "id", &self.id);
        put_str(&mut map, "ingredient_name", &self.ingredient_name);
        put_int(&mut map, "category_id", &self.category_id);
        put_str(&mut map, "type", &self.type_);
        put_str(&mut map, "ingredient_barcode", &self.ingredient_barcode);
        put_int(&mut map, "weight_ingredient", &self.weight_ingredient);
        put_int(&mut map, "loss_clear", &self.loss_clear);
        put_int(&mut map, "loss_cook", &self.loss_cook);
        put_int(&mut map, "loss_fry", &self.loss_fry);
        put_int(&mut map, "loss_stew", &self.loss_stew);
        put_int(&mut map, "loss_bake", &self.loss_bake);
        put_int(&mut map, "partial_write_off", &self.partial_write_off);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateIngredientsParams {
    pub ingredients: Vec<UpdateIngredientParams>,
}

impl UpdateIngredientsParams {
    pub fn json_body(&self) -> Value {
        Value::Array(self.ingredients.iter().map(|i| i.json_body()).collect())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoveIngredientParams {
    pub ingredient_id: i64,
}

impl RemoveIngredientParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("ingredient_id".to_string(), Value::from(self.ingredient_id));
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetCategoriesIngredientsParams {
    // Wire name is `1c`; emitted only when true.
    pub one_c: Option<bool>,
}

impl GetCategoriesIngredientsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if self.one_c == Some(true) {
            pairs.push(("1c".to_string(), "true".to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetCategoryIngredientsParams {
    pub category_id: Option<i64>,
    // Wire name is `1c`; emitted only when true.
    pub one_c: Option<bool>,
}

impl GetCategoryIngredientsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(category_id) = self.category_id {
            pairs.push(("category_id".to_string(), category_id.to_string()));
        }
        if self.one_c == Some(true) {
            pairs.push(("1c".to_string(), "true".to_string()));
        }
        pairs
    }
}

#[derive(Clone, PartialEq)]
pub struct IngredientCategory {
    pub category_id: i64,
    // Live responses use `name`; the documented table names it
    // `category_name`. Both spellings are accepted on read.
    pub name: String,
    pub id_1c: Option<String>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for IngredientCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("IngredientCategory")
            .field("category_id", &self.category_id)
            .field("name", &"<redacted>")
            .field("id_1c", &self.id_1c.as_ref().map(|_| "<redacted>"))
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_ingredient_category(value: &Value) -> Result<IngredientCategory, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("ingredient category item is not an object"));
    };
    let Some(category_id) = obj.get("category_id").and_then(int_like) else {
        return Err(invalid("ingredient category missing numeric category_id"));
    };
    // Fall back to category_name whenever name is absent or not a
    // usable string/number (e.g. null), not only when the key is absent.
    let Some(name) = obj
        .get("name")
        .and_then(str_like)
        .or_else(|| obj.get("category_name").and_then(str_like))
    else {
        return Err(invalid("ingredient category missing name"));
    };
    const KNOWN: &[&str] = &["category_id", "name", "category_name", "id_1c"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(IngredientCategory {
        category_id,
        name,
        id_1c: opt_str(obj, "id_1c"),
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateCategoryIngredientsParams {
    pub category_name: Option<String>,
}

impl CreateCategoryIngredientsParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_str(&mut map, "category_name", &self.category_name);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateCategoryIngredientsParams {
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
}

impl UpdateCategoryIngredientsParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "category_id", &self.category_id);
        put_str(&mut map, "category_name", &self.category_name);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoveCategoryIngredientsParams {
    pub category_id: i64,
    // 0 keeps ingredients in the category, 1 removes them; omitted
    // leaves the server default (0) in place.
    pub with_ingredients: Option<i64>,
}

impl RemoveCategoryIngredientsParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("category_id".to_string(), Value::from(self.category_id));
        put_int(&mut map, "with_ingredients", &self.with_ingredients);
        Value::Object(map)
    }
}

// Removal acks use a `success` string envelope rather than `response`.
// Only the documented positive notification, "removed", confirms the
// removal; any other value (including "" or "error") leaves the outcome
// unknown for this mutation path.
pub fn parse_success_ack(envelope: &Value, operation: &'static str) -> Result<bool, PosterError> {
    match envelope.get("success") {
        Some(Value::String(value)) if value == "removed" => Ok(true),
        _ => Err(PosterError::OutcomeUnknown { operation }),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetWorkshopsParams;

impl GetWorkshopsParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Clone, PartialEq)]
pub struct Workshop {
    pub workshop_id: i64,
    pub workshop_name: String,
    // Wire key is delete: 0 not removed, 1 removed. Removed workshops
    // remain readable through getWorkshop with this flag set.
    pub deleted: Option<i64>,
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for Workshop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let extra_len = self.extra.len();
        f.debug_struct("Workshop")
            .field("workshop_id", &self.workshop_id)
            .field("workshop_name", &"<redacted>")
            .field("deleted", &self.deleted)
            .field("extra_len", &extra_len)
            .finish()
    }
}

pub fn parse_workshop(value: &Value) -> Result<Workshop, PosterError> {
    let invalid = |reason: &str| PosterError::InvalidResponse {
        reason: reason.to_string(),
    };
    let Some(obj) = value.as_object() else {
        return Err(invalid("workshop item is not an object"));
    };
    // Live responses carry these fields as strings; numbers are tolerated.
    let Some(workshop_id) = obj.get("workshop_id").and_then(int_like) else {
        return Err(invalid("workshop missing numeric workshop_id"));
    };
    let Some(workshop_name) = obj.get("workshop_name").and_then(str_like) else {
        return Err(invalid("workshop missing workshop_name"));
    };
    const KNOWN: &[&str] = &["workshop_id", "workshop_name", "delete"];
    let mut extra = BTreeMap::new();
    for (k, v) in obj {
        if !KNOWN.contains(&k.as_str()) {
            extra.insert(k.clone(), v.clone());
        }
    }
    Ok(Workshop {
        workshop_id,
        workshop_name,
        deleted: opt_int(obj, "delete")?,
        extra,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GetWorkshopParams {
    pub workshop_id: Option<i64>,
}

impl GetWorkshopParams {
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(workshop_id) = self.workshop_id {
            pairs.push(("workshop_id".to_string(), workshop_id.to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateWorkshopParams {
    pub workshop_name: Option<String>,
}

impl CreateWorkshopParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_str(&mut map, "workshop_name", &self.workshop_name);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateWorkshopParams {
    pub workshop_id: Option<i64>,
    // Wire key is workshop_name; the docs example's product_name was
    // not verified live.
    pub workshop_name: Option<String>,
}

impl UpdateWorkshopParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "workshop_id", &self.workshop_id);
        put_str(&mut map, "workshop_name", &self.workshop_name);
        Value::Object(map)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoveWorkshopParams {
    pub workshop_id: i64,
}

impl RemoveWorkshopParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        map.insert("workshop_id".to_string(), Value::from(self.workshop_id));
        Value::Object(map)
    }
}

// Price values for updateProductPrice are integers sent unchanged, as
// decimal strings matching the documented wire type. The server multiplies
// the supplied integer by 100 (input 300 is stored as 30000) despite the
// docs calling the input cents; this SDK neither rescales nor divides.
fn put_price(map: &mut Map<String, Value>, key: &str, value: &Option<i64>) {
    if let Some(value) = value {
        map.insert(key.to_string(), Value::String(value.to_string()));
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProductPriceItem {
    pub id: Option<i64>,
    pub spot_id: Option<i64>,
    pub price: Option<i64>,
}

impl ProductPriceItem {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "id", &self.id);
        put_int(&mut map, "spot_id", &self.spot_id);
        put_price(&mut map, "price", &self.price);
        Value::Object(map)
    }
}

fn put_price_items(map: &mut Map<String, Value>, key: &str, items: &Option<Vec<ProductPriceItem>>) {
    if let Some(items) = items {
        map.insert(
            key.to_string(),
            Value::Array(items.iter().map(|i| i.json_body()).collect()),
        );
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateProductPriceParams {
    pub spot_id: Option<i64>,
    pub price: Option<i64>,
    pub product_id: Option<i64>,
    pub modificator_id: Option<i64>,
    // Wire shape of each entry (id/spot_id/price) is the same for
    // products and modifications.
    pub products: Option<Vec<ProductPriceItem>>,
    pub modifications: Option<Vec<ProductPriceItem>>,
}

impl UpdateProductPriceParams {
    pub fn json_body(&self) -> Value {
        let mut map = Map::new();
        put_int(&mut map, "spot_id", &self.spot_id);
        put_price(&mut map, "price", &self.price);
        put_int(&mut map, "product_id", &self.product_id);
        put_int(&mut map, "modificator_id", &self.modificator_id);
        put_price_items(&mut map, "products", &self.products);
        put_price_items(&mut map, "modifications", &self.modifications);
        Value::Object(map)
    }
}

// updateProductPrice acks use {"success": 1} with a numeric success.
// Any other shape is an undecodable 2xx ack, not a known rejection.
pub fn parse_product_price_ack(
    envelope: &Value,
    operation: &'static str,
) -> Result<bool, PosterError> {
    match envelope.get("success") {
        Some(Value::Number(n)) if n.as_i64() == Some(1) => Ok(true),
        _ => Err(PosterError::OutcomeUnknown { operation }),
    }
}

#[cfg(test)]
mod tests;
