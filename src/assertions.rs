use crate::models::{Snapshot, TestAssertion};
use anyhow::{anyhow, Result};
use colored::Colorize;
use serde_json::Value;

pub fn run(snapshot: &Snapshot, tests: &[TestAssertion]) -> Result<()> {
    let parsed: Value = serde_json::from_str(&snapshot.body).unwrap_or(Value::Null);

    for test in tests {
        let passed = match test.kind.as_str() {
            "status" => test.expected.as_u64() == Some(snapshot.status as u64),
            "body_contains" => test
                .expected
                .as_str()
                .is_some_and(|needle| snapshot.body.contains(needle)),
            "json_equals" => parsed == test.expected,
            "json_path_equals" => json_path_matches(&parsed, &test.expected),
            unknown => return Err(anyhow!("unsupported assertion type `{unknown}`")),
        };

        if passed {
            println!("{} {}", "✓".green(), test.kind);
        } else {
            println!("{} {}", "✗".red(), test.kind);
            return Err(anyhow!("assertion failed: {}", test.kind));
        }
    }
    Ok(())
}

fn json_path_matches(document: &Value, expected: &Value) -> bool {
    let Some(path) = expected.get("path").and_then(Value::as_str) else {
        return false;
    };
    let Some(expected_value) = expected.get("value") else {
        return false;
    };

    let path = path.strip_prefix("$.").unwrap_or(path);
    let actual = path
        .split('.')
        .try_fold(document, |node, segment| node.get(segment));
    actual == Some(expected_value)
}
