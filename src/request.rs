#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MethodKind {
    Get,
    Post,
}

#[derive(Clone, Debug)]
pub struct RequestSpec {
    pub method: MethodKind,
    pub path: String,
    pub query: Vec<(String, String)>,
    pub json_body: Option<serde_json::Value>,
}

impl RequestSpec {
    pub fn get(path: String, query: Vec<(String, String)>) -> Self {
        Self {
            method: MethodKind::Get,
            path,
            query,
            json_body: None,
        }
    }

    pub fn post(path: String, json_body: serde_json::Value) -> Self {
        Self {
            method: MethodKind::Post,
            path,
            query: Vec::new(),
            json_body: Some(json_body),
        }
    }
}
