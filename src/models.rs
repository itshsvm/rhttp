use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Profile {
    pub base_url: Option<String>,
    pub headers: Option<BTreeMap<String, String>>,
    pub bearer_token: Option<String>,
    pub timeout: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Collection {
    pub name: String,
    #[serde(default)]
    pub requests: Vec<CollectionRequest>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionRequest {
    pub name: String,
    pub method: String,
    pub url: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub query: BTreeMap<String, String>,
    pub body: Option<serde_json::Value>,
    #[serde(default)]
    pub tests: Vec<TestAssertion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestAssertion {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub expected: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub method: String,
    pub url: String,
    pub status: u16,
    pub elapsed_ms: u128,
    pub content_type: Option<String>,
    pub body: String,
}
