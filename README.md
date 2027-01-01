# smart-doc-rust

A tool that generates API documentation for Rust web projects (comparable to the Java [smart-doc](https://github.com/smart-doc-group/smart-doc)).

It **statically parses source code with `syn`** — no build artifacts or nightly toolchain required — and extracts endpoints from route declarations, struct definitions and doc comments. Output formats: Markdown, HTML, OpenAPI 3.0, Postman Collection.

## Features

- Static source parsing (based on `syn`), independent of build artifacts and nightly
- Extracts `///` doc comments and smart-doc style tags: `@param`, `@header`, `@return`, `@since`, `@deprecated`, `@example`, `@ignore`
- Framework adapters: axum, actix-web, custom `#[smart_doc(...)]` annotations, with `auto` detection
- Parses `#[serde(...)]` attributes: `rename`, `rename_all` (8 naming rules), `skip`, `default`, `flatten`, `skip_serializing_if`, ...
- Understands `Option<T>` (optional fields) and generic types (`Vec<T>`, `HashMap<K, V>`, custom generics like `Page<T>` / `ApiResult<T>` with argument substitution)
- Extracts JSON request bodies, JSON responses and query parameters from handler signatures (`Json<T>` / `Query<T>` / `web::Json<T>` / `web::Query<T>`)
- Global `requestHeaders` from the config are applied to every endpoint (same keys as smart-doc); per-route headers use the `@header` doc tag

## Feature Status

| Feature | Status |
| --- | --- |
| actix route macros (`#[get]`, `#[post]`, `#[put]`, `#[patch]`, `#[delete]`, `#[head]`) | Implemented |
| `#[route(...)]` multi-method routes | Implemented |
| `web::scope("/prefix")` prefix resolution | Implemented |
| Custom framework driven by `[framework]` config (route / controller macros, extractor mapping, response wrappers, ignore types) | Implemented |
| Configured doc type mapping (`[types]`, e.g. `Uuid = "string:uuid"`) | Implemented |
| `[server].base_path` path prefix | Implemented |
| Rust doc comments and tags (`@param`, `@header`, `@return`, `@since`, `@deprecated`, `@example`, `@ignore`) | Implemented |
| `web::Path<T>` (template variables and struct-typed fields) | Implemented |
| `web::Query<T>` | Implemented |
| `web::Json<T>` request body and response | Implemented |
| `web::Form<T>` url-encoded form body | Implemented |
| Cross-file struct lookup | Implemented (name-based global symbol table) |
| Generic responses (including nested generics like `ApiResult<Page<T>>`) | Implemented |
| Serde field attributes (`rename`, `rename_all`, `skip`, `default`, `flatten`, ...) | Implemented |
| Markdown output (AllInOne and per-group `<group>Api.md`) | Implemented |
| HTML online docs (`serve`) | Implemented |
| OpenAPI 3.0 | Implemented |
| Postman collection | Implemented |
| Mock request / response examples | Implemented |
- Generates sample JSON (mock data) from the data model, used for Postman request bodies and `@example` tags

## Project Structure

```
smart-doc-rust/
├── crates/
│   ├── smart-doc-cli/        CLI entry (cargo-smart-doc binary, i.e. the `cargo smart-doc` subcommand)
│   ├── smart-doc-core/       Config, documentation model, error definitions
│   ├── smart-doc-parser/     Source scanning (syn AST), attribute macros, doc comments, serde attributes
│   ├── smart-doc-resolver/   Symbol table, module paths, generic substitution, type mapping
│   ├── smart-doc-framework/  Framework adapters: axum / actix-web / custom
│   ├── smart-doc-generator/  Output: Markdown / HTML / OpenAPI / Postman
│   └── smart-doc-mock/       Mock / example data generation
├── templates/                Custom templates (reserved)
├── examples/                 Example projects (axum-demo / actix-demo)
└── tests/                    Integration tests and fixtures (reserved)
```

Pipeline:

```
Scanner ──► ast/comment/attribute/serde_attr ──► SymbolTable ──► FrameworkAdapter ──► ApiDoc ──► Generator
(scan)         (syntax & comment extraction)      (resolution)      (route extraction)  (model)     (output)
```

## Quick Start

```bash
# Install (after publishing to crates.io; the installed binary is cargo-smart-doc, enabling `cargo smart-doc`)
cargo install smart-doc-cli

# Or install from this repository
cargo install --path crates/smart-doc-cli

# Initialize the config (infers project name and framework from Cargo.toml)
cargo smart-doc init

# Generate documentation
cargo smart-doc generate

# Limit output formats / specify a config file
cargo smart-doc generate --format openapi
cargo smart-doc generate --config smart-doc.toml
```

## Command Line

| Command | Description |
| --- | --- |
| `cargo smart-doc init [--force]` | Write `smart-doc.toml`; infers the project name and framework (axum / actix-web / auto) from the `Cargo.toml` in the same directory; requires `--force` to overwrite an existing file |
| `cargo smart-doc generate [--format <fmt>] [--output-dir <dir>] [--framework <fw>]` | Generate docs and update the baseline snapshot `smart-doc-snapshot.json` |
| `cargo smart-doc serve [--port 9000] [--host 127.0.0.1]` | Start a local documentation server; `/` HTML docs (regenerated on every request), `/markdown`, `/openapi.json`, `/postman.json` |
| `cargo smart-doc watch [--interval 1000]` | Poll source files (default 1000ms) and regenerate automatically on change |
| `cargo smart-doc check` | Check documentation completeness: missing descriptions on endpoints/models/fields, undocumented path parameters, duplicate routes; non-zero exit code on issues, usable as a CI gate |
| `cargo smart-doc diff [--baseline <path>]` | Compare current sources against the baseline snapshot and detect breaking changes (removed endpoints/fields/enum values, field type changes, optional→required, added required fields, ...); non-zero exit code when breaking changes exist |

`--config <path>` is a global option and may appear before or after the subcommand (default `smart-doc.toml`). All error messages and help output are in English.

**Baseline snapshot workflow**: `generate` saves the current documentation model as `smart-doc-snapshot.json` in the output directory. After modifying sources, run `diff` to see compatibility changes relative to the last generation; re-run `generate` to update the baseline once the changes are intended. In CI, point `--baseline` at an old snapshot checked out from the main branch.

Try it with the example projects (no install required):

```bash
cargo run -p smart-doc-cli -- generate --config examples/axum-demo/smart-doc.toml --output-dir target/smart-doc-demo
cargo run -p smart-doc-cli -- serve --config examples/axum-demo/smart-doc.toml --port 9000
cargo run -p smart-doc-cli -- check --config examples/axum-demo/smart-doc.toml
```

## Configuration (smart-doc.toml)

```toml
[project]
name = "my-project"
version = "1.0.0"
description = "My project API documentation"

[server]
url = "http://localhost:8080"
base_path = ""            # optional prefix prepended to every endpoint path (e.g. "/api")

[scan]
include = ["src"]         # relative paths resolve against this file's directory
exclude = ["src/tests", "src/mock"]

[framework]
name = "custom"           # auto | axum | actix | custom

[framework.routes]        # route macro name -> HTTP method (custom adapter)
get = "GET"
post = "POST"

[framework.controller]    # macros marking a controller; first string arg is a path prefix
macros = ["controller", "rest_controller"]

[framework.extractors]    # extractor type name -> body | query | path | form | header
Json = "body"
Query = "query"
Path = "path"
Form = "form"
Header = "header"

[framework.response]
transparent_wrappers = ["Json"]        # unwrapped to find the response body
result_types = ["Result", "AppResult"] # unwrapped to their first type argument

[framework.ignore]
types = ["State", "Extension", "HttpRequest", "DatabaseConnection"]

[types]                   # doc type mapping: Rust type name -> "base" or "base:format"
Uuid = "string:uuid"
DateTime = "string:date-time"
Decimal = "string:decimal"

[output]
directory = "target/smart-doc"
formats = ["markdown", "html", "openapi", "postman"]
all_in_one = true         # false: one `<group>Api.md` per handler group

[mock]
enabled = true            # false: omit mock-based request / response examples
locale = "en"

# Global request headers applied to every endpoint (same keys as smart-doc)
# [[requestHeaders]]
# name = "token"
# type = "string"
# desc = "Authentication token"
# value = "kk"
# required = false
```

| Section | Key | Default | Description |
| --- | --- | --- | --- |
| `project` | `name` / `version` / `description` | `"smart-doc"` / `"1.0.0"` / `""` | Title, OpenAPI `info.version` / `info.description` |
| `server` | `url` | `"http://localhost:8080"` | Server address used in OpenAPI servers and request examples |
| `server` | `base_path` | `""` | Prefix prepended to every endpoint path |
| `scan` | `include` / `exclude` | `["src"]` / `[]` | Source roots and excluded path fragments |
| `framework` | `name` | `"auto"` | `auto` / `axum` / `actix` / `custom` |
| `framework` | `routes` / `controller` / `extractors` / `response` / `ignore` | `{}` / `[]` / `{}` / `[]` / `[]` | Used by the `custom` adapter (see below) |
| `types` | mapping | `{}` | Rust type name -> `"base"` or `"base:format"`; affects Markdown types, OpenAPI `type`/`format` and mock defaults |
| `output` | `directory` / `formats` / `all_in_one` | `"target/smart-doc"` / `["markdown", "openapi"]` / `true` | Output location and formats |
| `mock` | `enabled` / `locale` / `use_example_tag` / `max_depth` | `true` / `"en"` / `true` / `5` | Mock example rendering, `@example` preference, nesting depth |
| `requestHeaders` | array | `[]` | Global request headers for every endpoint (`name`, `type`, `desc`, `value`, `required`) |

CLI options `--format`, `--output-dir` and `--framework` override the corresponding config fields.

## Supported Patterns

### Doc comments and tags

```rust
/// List users
///
/// @param page Page number, starting from 1
/// @return List of users
/// @since 1.0.0
pub async fn list_users() {}
```

Per-route request headers are declared with `@header name [required] description`
(merged with the global `requestHeaders` from the config; route-level headers win
on a name conflict):

```rust
/// Export feature flags
///
/// @header X-Trace-Id Trace ID used to correlate requests
/// @header X-Api-Key required API key issued by the console
pub async fn export_flags() {}
```

`@example` on a field is emitted as the example value in docs, OpenAPI and mock data:

```rust
/// Username
/// @example "alice"
pub user_name: String,
```

### axum

```rust
Router::new()
    .route("/api/users", get(list_users).post(create_user))
    .route("/api/users/{id}", get(get_user).delete(delete_user))
```

### actix-web

```rust
/// Get user
#[get("/users/{id}")]
pub async fn get_user() {}

/// Create or update user
#[route("/users", method = "POST", method = "PUT")]
pub async fn save_user() {}

/// Download a file version (`web::Path<T>` struct types and docs come from its fields)
#[get("/files/{file_id}/versions/{version}")]
pub async fn download_file_version(_path: web::Path<FileVersionPath>) -> web::Json<ApiResult<String>> {}

/// Search orders (`web::Query<T>` becomes the query parameters)
#[get("/orders/search")]
pub async fn search_orders(_query: web::Query<OrderSearchQuery>) -> web::Json<Page<Order>> {}

/// Login with form data (`web::Form<T>` produces a url-encoded body example)
#[post("/auth/login")]
pub async fn login(_form: web::Form<LoginForm>) -> web::Json<ApiResult<String>> {}
```

### Custom framework (configuration-driven, `name = "custom"`)

With `[framework]` configured (see `smart-doc.toml.example`), any attribute-macro
framework can be documented: route macros from `[framework.routes]`, controller
prefixes from `[framework.controller].macros` (inline `mod` or `impl` block),
extractor parameters from `[framework.extractors]`, response wrappers from
`[framework.response]`, and ignored parameter types from `[framework.ignore]`:

```rust
#[rest_controller("/users")]
mod users {
    /// Create user
    #[post("/")]
    pub async fn create_user(
        _state: State<AppState>,          // ignored (`State` in `framework.ignore.types`)
        _body: Json<CreateUserReq>,       // `Json = "body"` -> Body-parameters
    ) -> Result<Json<User>, AppError> {}  // `Result` + `Json` unwrapped -> Response-fields
}
```

The `#[smart_doc(method = "GET", path = "/users/{id}")]` annotation is still
supported in `custom` and `auto` modes.

### serde attributes

```rust
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: i64,                  // documented as id
    pub user_name: String,        // documented as userName
    pub email: Option<String>,    // optional
    #[serde(skip)]
    pub internal: String,         // omitted from docs
    #[serde(rename = "uid")]
    pub uid_raw: i64,             // documented as uid
}
```

## Development

```bash
cargo build          # build
cargo test           # run all unit tests

# or with the Makefile (examples: examples/axum-demo, examples/actix-demo)
make test            # run all tests
make doc-examples    # generate docs for both examples (target/smart-doc-demo*)
make doc-example     # axum example only (alias: doc-axum)
make doc-actix       # actix-web example only
make check-example   # check axum example docs (actix: check-actix)
make diff-example    # compatibility diff for axum example (actix: diff-actix)
make serve-example   # axum example doc server at http://127.0.0.1:9000 (actix: serve-actix, port 9001)
make clean-docs      # remove example docs output
```

## Known Limitations / Roadmap

- axum: `Router::nest` path prefixes are not supported yet; typed header extractors are not extracted yet (JSON bodies, JSON responses, `Path<T>` and `Query<T>` parameters are)
- actix-web: `web::resource(...).route(...)` chained declarations are not supported yet
- Typed header extractors (actix `web::Header<T>`, custom `FromRequest` extractors, axum `TypedHeader`) are not parsed; declare per-route headers with the `@header` doc tag and shared ones with `requestHeaders` in the config
- The `@ignore` tag is not wired into route extraction yet
- HTML output uses a built-in template; custom templates in `templates/` are not implemented yet

## License

Apache-2.0
