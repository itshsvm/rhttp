use crate::models::Profile;
use anyhow::Result;
use std::{collections::BTreeMap, fs, path::PathBuf};

pub fn expand_env(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut rest = input;

    while let Some(start) = rest.find("${") {
        output.push_str(&rest[..start]);
        let tail = &rest[start + 2..];
        let Some(end) = tail.find('}') else {
            output.push_str(&rest[start..]);
            return output;
        };
        let name = &tail[..end];
        output.push_str(&std::env::var(name).unwrap_or_default());
        rest = &tail[end + 1..];
    }

    output.push_str(rest);
    output
}

pub fn load_profile(name: &str) -> Result<Profile> {
    let path = PathBuf::from("profiles").join(format!("{name}.toml"));
    if !path.exists() {
        anyhow::bail!("profile `{name}` not found at {}", path.display());
    }
    let raw = fs::read_to_string(path)?;
    let mut profile: Profile = toml::from_str(&raw)?;
    if let Some(headers) = profile.headers.as_mut() {
        for value in headers.values_mut() {
            *value = expand_env(value);
        }
    }
    if let Some(token) = profile.bearer_token.as_mut() {
        *token = expand_env(token);
    }
    Ok(profile)
}

pub fn merge_headers(
    defaults: Option<BTreeMap<String, String>>,
    overrides: BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let mut result = defaults.unwrap_or_default();
    result.extend(overrides);
    result
}
