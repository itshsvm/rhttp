use anyhow::{Context, Result};
use reqwest::{
    header::{HeaderMap, HeaderName, HeaderValue},
    Method,
};
use std::{collections::BTreeMap, time::Instant};

use crate::{config::expand_env, models::Snapshot};

pub struct RequestOptions {
    pub method: Method,
    pub url: String,
    pub headers: BTreeMap<String, String>,
    pub query: BTreeMap<String, String>,
    pub body: Option<serde_json::Value>,
    pub bearer: Option<String>,
    pub timeout_secs: u64,
    pub max_redirects: usize,
    pub insecure: bool,
}

pub async fn execute(options: RequestOptions) -> Result<Snapshot> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(options.timeout_secs))
        .redirect(reqwest::redirect::Policy::limited(options.max_redirects))
        .danger_accept_invalid_certs(options.insecure)
        .build()
        .context("failed to build HTTP client")?;

    let mut headers = HeaderMap::new();
    for (name, value) in options.headers {
        let name = HeaderName::from_bytes(name.trim().as_bytes())
            .with_context(|| format!("invalid header name `{name}`"))?;
        let value = HeaderValue::from_str(&expand_env(&value))
            .with_context(|| format!("invalid value for header `{name}`"))?;
        headers.insert(name, value);
    }

    let mut request = client
        .request(options.method.clone(), expand_env(&options.url))
        .headers(headers)
        .query(&options.query);

    if let Some(token) = options.bearer {
        request = request.bearer_auth(expand_env(&token));
    }
    if let Some(body) = options.body {
        request = request.json(&body);
    }

    let started = Instant::now();
    let response = request.send().await.context("HTTP request failed")?;
    let status = response.status().as_u16();
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let final_url = response.url().to_string();
    let bytes = response
        .bytes()
        .await
        .context("failed to read response body")?;

    Ok(Snapshot {
        method: options.method.to_string(),
        url: final_url,
        status,
        elapsed_ms: started.elapsed().as_millis(),
        content_type,
        body: String::from_utf8_lossy(&bytes).into_owned(),
    })
}
