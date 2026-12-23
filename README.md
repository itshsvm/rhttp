<div align="center">

# ⚡ rhttp

### The command-line HTTP workbench built for Rust-powered workflows.

**Send requests. Run API checks. Keep a history. Ship with confidence.**

[![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust)](https://www.rust-lang.org/)
[![Version](https://img.shields.io/badge/version-1.1.0-7c3aed)](Cargo.toml)
[![License](https://img.shields.io/badge/license-MIT-22c55e)](LICENSE)

</div>

---

`rhttp` is a lightweight, modular HTTP client and API testing toolkit that lives in your terminal. It gives you the essentials for everyday API work—request execution, reusable TOML collections, assertions, response snapshots, local history, and HTML reports—without making you leave your shell.

Whether you're poking an endpoint, checking a development API, or running a small smoke-test collection, `rhttp` keeps the workflow fast, scriptable, and easy to inspect.

## ✨ What you get

| Capability | What it does |
| --- | --- |
| **HTTP requests** | Send `GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `HEAD`, and `OPTIONS` requests. |
| **Request configuration** | Add headers, query parameters, JSON payloads, and file-based input. |
| **Authentication** | Use bearer tokens or Basic authentication. |
| **Profiles** | Load reusable headers, bearer tokens, and timeout settings from TOML. |
| **API collections** | Define and execute ordered request collections in TOML. |
| **Assertions** | Check response status, body text, full JSON values, and simple JSON paths. |
| **Request history** | Store request metadata locally in SQLite and inspect recent runs. |
| **Response reports** | Generate readable HTML and machine-friendly JSON snapshots. |
| **Snapshot comparison** | Compare saved responses and inspect status, latency, and body changes. |
| **Postman conversion** | Import and export a supported subset of Postman Collection v2.1. |
| **Shell completion** | Generate completions for Bash, Zsh, Fish, PowerShell, and Elvish. |

## 🚀 Get started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) and Cargo
- A supported operating system with a working Rust toolchain

### Build from source

```bash
git clone <your-repository-url>
cd rhttp
cargo build --release
```

The executable will be available at:

```bash
./target/release/rhttp
```

You can also run it directly during development:

```bash
cargo run -- --help
```

## 🧪 Quick start

### Make a request

```bash
rhttp request get https://jsonplaceholder.typicode.com/todos/1
```

### Send JSON

```bash
rhttp request post https://httpbin.org/post \
  --header "Accept: application/json" \
  --json '{"message":"hello from rhttp","powered_by":"Rust"}'
```

### Add query parameters and headers

```bash
rhttp request get "https://httpbin.org/anything" \
  --query "page=2" \
  --query "limit=10" \
  --header "X-Client: rhttp"
```

### Authenticate with a bearer token

```bash
rhttp request get https://api.example.com/me \
  --bearer "$API_TOKEN"
```

Or provide the token through the environment:

```bash
export RHTTP_BEARER_TOKEN="$API_TOKEN"
rhttp request get https://api.example.com/me
```

### Use Basic authentication

```bash
rhttp request get https://api.example.com/private \
  --basic-username "demo" \
  --basic-password "$API_PASSWORD"
```

`RHTTP_BASIC_PASSWORD` can also provide the password through the environment.

### Load a profile

```bash
rhttp request get https://api.example.com/health --profile dev
```

Profiles are read from `profiles/<name>.toml`. For example:

```toml
# profiles/dev.toml
timeout = 15

[headers]
Accept = "application/json"
X-Environment = "development"
```

## 📚 Collections: describe once, run whenever

Put related requests and checks in a TOML file, then execute the collection in order.

```toml
name = "Example API smoke tests"

[[requests]]
name = "Fetch todo"
method = "GET"
url = "https://jsonplaceholder.typicode.com/todos/1"

[[requests.tests]]
type = "status"
expected = 200

[[requests.tests]]
type = "body_contains"
expected = "title"
```

Run it:

```bash
rhttp run collections/example.toml
```

A collection request supports these fields:

- `name` — human-readable request name
- `method` — HTTP method
- `url` — request URL
- `headers` — optional key/value map
- `query` — optional query-parameter map
- `body` — optional JSON value
- `tests` — optional list of assertions

### Available assertions

| Type | Example `expected` value | Meaning |
| --- | --- | --- |
| `status` | `200` | Response status must match. |
| `body_contains` | `"success"` | Response body must contain the text. |
| `json_equals` | `{ "ok": true }` | Parsed response JSON must equal the expected JSON value. |
| `json_path_equals` | `{ "path": "$.data.id", "value": 42 }` | A simple dot-separated JSON path must match the expected value. |

Example JSON-path assertion:

```toml
[[requests.tests]]
type = "json_path_equals"
expected = { path = "$.data.id", value = 42 }
```

Assertions stop the collection when one fails, making failures visible in automation.

## 🗂️ History and response snapshots

Every successful request execution is recorded in a local SQLite database at `rhttp-data/history.sqlite`.

Show recent requests:

```bash
rhttp history
rhttp history --limit 50
```

By default, a standalone request also writes two report files to the `reports/` directory:

- `*.json` — structured response snapshot
- `*.html` — human-readable response report

Choose another output directory or disable report generation:

```bash
rhttp request get https://httpbin.org/get --report-dir artifacts/http
rhttp request get https://httpbin.org/get --no-report
```

Compare two saved JSON snapshots:

```bash
rhttp compare reports/response-old.json reports/response-new.json
```

Or compare a new response with a previously saved snapshot:

```bash
rhttp request get https://api.example.com/version \
  --compare-with snapshots/baseline.json
```

## 🔁 Postman collection conversion

Convert a supported Postman Collection v2.1 file into an `rhttp` TOML collection:

```bash
rhttp postman import postman_collection.json collections/imported.toml
```

Export a TOML collection:

```bash
rhttp postman export collections/example.toml postman_export.json
```

**Compatibility note:** conversion currently covers top-level request items, raw URLs, headers, and raw JSON request bodies. Nested folders, scripts, variables, inherited authentication, and other advanced Postman features are not mapped.

## 🛠️ CLI reference

```text
rhttp request <METHOD> <URL> [OPTIONS]
rhttp run <FILE> [--profile <NAME>]
rhttp history [--limit <N>]
rhttp compare <LEFT> <RIGHT>
rhttp profile <NAME>
rhttp completion <SHELL>
rhttp postman import <INPUT> <OUTPUT>
rhttp postman export <INPUT> <OUTPUT>
```

Useful request options:

| Option | Description |
| --- | --- |
| `-H, --header <KEY: VALUE>` | Add a request header. Repeatable. |
| `-q, --query <KEY=VALUE>` | Add a query parameter. Repeatable. |
| `--json <JSON>` | Send an inline JSON payload. |
| `--json-file <PATH>` | Read a JSON payload from a file. |
| `--body-file <PATH>` | Read UTF-8 text from a file and send it as a JSON string. |
| `--bearer <TOKEN>` | Set a bearer token. |
| `--basic-username <USERNAME>` | Basic-auth username. |
| `--basic-password <PASSWORD>` | Basic-auth password; `RHTTP_BASIC_PASSWORD` is supported. |
| `--timeout <SECONDS>` | Request timeout; defaults to `30`. |
| `--max-redirects <N>` | Maximum redirects; defaults to `10`. |
| `--insecure` | Accept invalid TLS certificates. Use only when you understand the risk. |
| `--fail-on-http-error` | Return an error for HTTP status codes `400` and above. |
| `--profile <NAME>` | Load `profiles/<name>.toml`. |
| `--report-dir <PATH>` | Set the report output directory; defaults to `reports`. |
| `--no-report` | Skip report generation. |
| `--compare-with <PATH>` | Compare the response body with a saved snapshot. |

Generate shell completions:

```bash
rhttp completion bash
rhttp completion zsh
rhttp completion fish
rhttp completion powershell
rhttp completion elvish
```

## 🧱 Project layout

```text
rhttp/
├── collections/
│   └── example.toml
├── profiles/
│   └── dev.toml
├── templates/
│   └── report.html
├── src/
│   ├── assertions.rs
│   ├── cli.rs
│   ├── config.rs
│   ├── history.rs
│   ├── http_client.rs
│   ├── models.rs
│   ├── postman.rs
│   ├── report.rs
│   └── main.rs
├── Cargo.toml
└── README.md
```

Each module has a focused responsibility: CLI parsing, configuration, HTTP execution, data models, history, assertions, Postman conversion, and reporting.

## 🔐 Security & practical notes

- Avoid putting real secrets directly in shell history or committed profile files. Prefer environment variables.
- `--insecure` disables TLS certificate validation. It is intended for controlled development environments, not normal production use.
- Request reports contain response content. Treat generated snapshots and reports as potentially sensitive.
- Environment placeholders in supported string values use the `${VARIABLE}` form.

## ⚠️ Current scope

A few deliberate boundaries are worth knowing:

- `--body-file` reads UTF-8 text and sends it as a JSON string. Use `--json-file` for a JSON document.
- The profile model includes `base_url`, but relative URL resolution against it is not implemented yet.
- Postman import/export supports a subset of Collection v2.1; it is not a full-fidelity round trip.
- Reports are currently HTML and JSON. PDF output is not included.
- This project has not been verified with `cargo check` or automated tests in the authoring environment. Run the checks below with your local Rust toolchain before relying on it in production.

## 🧰 Development

Format the code and check the project:

```bash
cargo fmt
cargo check
cargo test
```

Build an optimized binary:

```bash
cargo build --release
```

## 🤝 Contributing

Issues, bug reports, and pull requests are welcome. Keep changes focused, document behavior that affects users, and add tests when introducing new functionality.

## 📄 License

This project is released under the MIT License. See [`LICENSE`](LICENSE) for details.