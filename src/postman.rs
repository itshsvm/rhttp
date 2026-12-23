use crate::models::{Collection, CollectionRequest};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};

#[derive(Serialize, Deserialize)]
struct PostmanCollection {
    info: PostmanInfo,
    #[serde(default)]
    item: Vec<PostmanItem>,
}
#[derive(Serialize, Deserialize)]
struct PostmanInfo {
    name: String,
    #[serde(rename = "_postman_id", skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    schema: String,
}
#[derive(Serialize, Deserialize)]
struct PostmanItem {
    name: String,
    request: PostmanRequest,
}
#[derive(Serialize, Deserialize)]
struct PostmanRequest {
    method: String,
    #[serde(default)]
    header: Vec<PostmanHeader>,
    url: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    body: Option<PostmanBody>,
}
#[derive(Serialize, Deserialize)]
struct PostmanHeader {
    key: String,
    value: String,
}
#[derive(Serialize, Deserialize)]
struct PostmanBody {
    mode: String,
    raw: String,
}

pub fn import(input: PathBuf, output: PathBuf) -> Result<()> {
    let postman: PostmanCollection = serde_json::from_slice(&fs::read(input)?)?;
    let requests = postman
        .item
        .into_iter()
        .map(|item| {
            let url = item
                .request
                .url
                .get("raw")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let headers = item
                .request
                .header
                .into_iter()
                .map(|header| (header.key, header.value))
                .collect();
            let body = item.request.body.and_then(|body| {
                (body.mode == "raw")
                    .then(|| serde_json::from_str(&body.raw).ok())
                    .flatten()
            });
            CollectionRequest {
                name: item.name,
                method: item.request.method,
                url,
                headers,
                query: BTreeMap::new(),
                body,
                tests: Vec::new(),
            }
        })
        .collect();

    let collection = Collection {
        name: postman.info.name,
        requests,
    };
    fs::write(output, toml::to_string_pretty(&collection)?)?;
    Ok(())
}

pub fn export(input: PathBuf, output: PathBuf) -> Result<()> {
    let collection: Collection = toml::from_str(&fs::read_to_string(input)?)?;
    let items = collection
        .requests
        .into_iter()
        .map(|request| {
            let headers = request
                .headers
                .into_iter()
                .map(|(key, value)| PostmanHeader { key, value })
                .collect();
            let body = request.body.map(|value| PostmanBody {
                mode: "raw".to_owned(),
                raw: value.to_string(),
            });
            PostmanItem {
                name: request.name,
                request: PostmanRequest {
                    method: request.method,
                    header: headers,
                    url: serde_json::json!({ "raw": request.url }),
                    body,
                },
            }
        })
        .collect();

    let postman = PostmanCollection {
        info: PostmanInfo {
            name: collection.name,
            id: None,
            schema: "https://schema.getpostman.com/json/collection/v2.1.0/collection.json"
                .to_owned(),
        },
        item: items,
    };
    fs::write(output, serde_json::to_vec_pretty(&postman)?)?;
    Ok(())
}
