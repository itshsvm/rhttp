use crate::models::Snapshot;
use anyhow::Result;
use colored::Colorize;
use std::{fs, path::Path};

const DEFAULT_TEMPLATE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width">
<title>rhttp report</title><style>
:root{color-scheme:dark}body{background:#0b1020;color:#e8edf7;font:15px system-ui;margin:40px}
main{max-width:900px;margin:auto;background:#192235;padding:28px;border-radius:18px}
pre{white-space:pre-wrap;overflow-wrap:anywhere;background:#0c1220;padding:16px;border-radius:8px}
.ok{color:#71dfaa}</style></head><body><main>
<h1>🚀 rhttp response report</h1><h2 class="ok">{{status}} · {{method}}</h2>
<p>{{url}}</p><p>{{elapsed_ms}} ms · {{content_type}}</p><pre>{{body}}</pre>
</main></body></html>"#;

pub fn write(snapshot: &Snapshot, directory: &Path) -> Result<()> {
    fs::create_dir_all(directory)?;
    let base = format!("response-{}-{}", snapshot.status, snapshot.elapsed_ms);
    fs::write(
        directory.join(format!("{base}.json")),
        serde_json::to_vec_pretty(snapshot)?,
    )?;

    let template =
        fs::read_to_string("templates/report.html").unwrap_or_else(|_| DEFAULT_TEMPLATE.to_owned());
    let html = template
        .replace("{{method}}", &escape(&snapshot.method))
        .replace("{{url}}", &escape(&snapshot.url))
        .replace("{{status}}", &snapshot.status.to_string())
        .replace("{{elapsed_ms}}", &snapshot.elapsed_ms.to_string())
        .replace(
            "{{content_type}}",
            &escape(snapshot.content_type.as_deref().unwrap_or("unknown")),
        )
        .replace("{{body}}", &escape(&snapshot.body));

    fs::write(directory.join(format!("{base}.html")), html)?;
    Ok(())
}

pub fn compare(left: &Snapshot, right: &Snapshot) {
    println!("Status: {} -> {}", left.status, right.status);
    println!("Latency: {}ms -> {}ms", left.elapsed_ms, right.elapsed_ms);
    println!(
        "Body: {}",
        if left.body == right.body {
            "identical".green()
        } else {
            "different".yellow()
        }
    );
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
