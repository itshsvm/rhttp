mod assertions;
mod cli;
mod config;
mod history;
mod http_client;
mod models;
mod postman;
mod report;

use anyhow::{anyhow, Result};
use clap::Parser;
use colored::Colorize;
use std::{collections::BTreeMap, fs};

use cli::{Cli, Command, HttpMethod, PostmanCommand, Shell};
use config::{expand_env, load_profile};
use http_client::{execute, RequestOptions};
use models::{Collection, Snapshot};

#[tokio::main]
async fn main() -> Result<()> {
    if let Err(error) = run().await {
        eprintln!("{} {error:#}", "error:".red().bold());
        std::process::exit(1);
    }
    Ok(())
}

async fn run() -> Result<()> {
    match Cli::parse().command {
        Command::Request(args) => {
            let profile = args
                .profile
                .as_deref()
                .map(load_profile)
                .transpose()?
                .unwrap_or_default();
            let mut headers = profile.headers.unwrap_or_default();

            for raw in args.headers {
                let (name, value) = raw
                    .split_once(':')
                    .ok_or_else(|| anyhow!("invalid header `{raw}`; expected `Name: Value`"))?;
                headers.insert(name.trim().to_owned(), value.trim().to_owned());
            }

            if let (Some(username), Some(password)) = (&args.basic_username, &args.basic_password) {
                use base64::Engine;
                let credentials = format!("{username}:{password}");
                headers.insert(
                    "Authorization".into(),
                    format!(
                        "Basic {}",
                        base64::engine::general_purpose::STANDARD.encode(credentials)
                    ),
                );
            } else if args.basic_username.is_some() || args.basic_password.is_some() {
                return Err(anyhow!(
                    "basic authentication requires both username and password"
                ));
            }

            let query = parse_pairs(args.query, "query")?;
            let body = read_body(args.json, args.json_file, args.body_file)?;
            let options = RequestOptions {
                method: args.method.into(),
                url: expand_env(&args.url),
                headers,
                query,
                body,
                bearer: args.bearer.or(profile.bearer_token),
                timeout_secs: profile.timeout.unwrap_or(args.timeout),
                max_redirects: args.max_redirects,
                insecure: args.insecure,
            };

            let snapshot = execute(options).await?;
            print_snapshot(&snapshot);
            history::save(&snapshot)?;

            if !args.no_report {
                report::write(&snapshot, &args.report_dir)?;
            }
            if let Some(previous) = args.compare_with {
                let old: Snapshot = serde_json::from_slice(&fs::read(previous)?)?;
                println!(
                    "Body comparison: {}",
                    if old.body == snapshot.body {
                        "identical".green()
                    } else {
                        "different".yellow()
                    }
                );
            }
            if args.fail_on_http_error && snapshot.status >= 400 {
                return Err(anyhow!("HTTP request returned status {}", snapshot.status));
            }
        }

        Command::Run { file, profile } => {
            let collection: Collection = toml::from_str(&fs::read_to_string(file)?)?;
            let settings = profile
                .as_deref()
                .map(load_profile)
                .transpose()?
                .unwrap_or_default();
            println!("{} {}", "Collection:".bold(), collection.name);

            for item in collection.requests {
                let mut headers = settings.headers.clone().unwrap_or_default();
                headers.extend(item.headers);
                let options = RequestOptions {
                    method: reqwest::Method::from_bytes(item.method.to_uppercase().as_bytes())?,
                    url: expand_env(&item.url),
                    headers,
                    query: item
                        .query
                        .into_iter()
                        .map(|(k, v)| (k, expand_env(&v)))
                        .collect(),
                    body: item.body,
                    bearer: settings.bearer_token.clone(),
                    timeout_secs: settings.timeout.unwrap_or(30),
                    max_redirects: 10,
                    insecure: false,
                };
                let snapshot = execute(options).await?;
                println!(
                    "{} · {} · {}ms",
                    item.name, snapshot.status, snapshot.elapsed_ms
                );
                assertions::run(&snapshot, &item.tests)?;
                history::save(&snapshot)?;
            }
        }

        Command::History { limit } => history::print_recent(limit)?,
        Command::Compare { left, right } => {
            let a: Snapshot = serde_json::from_slice(&fs::read(left)?)?;
            let b: Snapshot = serde_json::from_slice(&fs::read(right)?)?;
            report::compare(&a, &b);
        }
        Command::Profile { name } => {
            let value = load_profile(&name)?;
            println!("{}", toml::to_string_pretty(&value)?);
        }
        Command::Completion { shell } => cli::print_completion(shell),
        Command::Postman { action } => match action {
            PostmanCommand::Import { input, output } => postman::import(input, output)?,
            PostmanCommand::Export { input, output } => postman::export(input, output)?,
        },
    }

    Ok(())
}

fn parse_pairs(values: Vec<String>, label: &str) -> Result<BTreeMap<String, String>> {
    values
        .into_iter()
        .map(|raw| {
            let (key, value) = raw
                .split_once('=')
                .ok_or_else(|| anyhow!("invalid {label} `{raw}`; expected `key=value`"))?;
            Ok((key.to_owned(), expand_env(value)))
        })
        .collect()
}

fn read_body(
    inline: Option<String>,
    json_file: Option<std::path::PathBuf>,
    body_file: Option<std::path::PathBuf>,
) -> Result<Option<serde_json::Value>> {
    if let Some(value) = inline {
        return Ok(Some(serde_json::from_str(&expand_env(&value))?));
    }
    if let Some(path) = json_file {
        return Ok(Some(serde_json::from_slice(&fs::read(path)?)?));
    }
    if let Some(path) = body_file {
        let bytes = fs::read(path)?;
        let value = String::from_utf8(bytes).map_err(|_| {
            anyhow!("--body-file currently expects a UTF-8 text file; use --json-file for JSON")
        })?;
        return Ok(Some(serde_json::Value::String(value)));
    }
    Ok(None)
}

fn print_snapshot(snapshot: &Snapshot) {
    let status = if snapshot.status < 400 {
        snapshot.status.to_string().green()
    } else {
        snapshot.status.to_string().red()
    };
    println!("{status} {} · {}ms", snapshot.method, snapshot.elapsed_ms);
    println!("{}", snapshot.url);
    if !snapshot.body.is_empty() {
        println!("{}", snapshot.body);
    }
}
