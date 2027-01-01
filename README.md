# smart-doc-rust

A tool that generates API documentation for Rust web projects (comparable to the Java [smart-doc](https://github.com/smart-doc-group/smart-doc)).

It **statically parses source code with `syn`** — no build artifacts or nightly toolchain required — and extracts endpoints from route declarations, struct definitions and doc comments. Output formats: Markdown, HTML, OpenAPI 3.0, Postman Collection.

## Features

- Static source parsing (based on `syn`), independent of build artifacts and nightly
- Extracts `///` doc comments and smart-doc style tags: `@param`, `@return`, `@since`, `@deprecated`, `@example`, `@ignore`
- Framework adapters: axum, actix-web, custom `#[smart_doc(...)]` annotations, with `auto` detection
- Parses `#[serde(...)]` attributes: `rename`, `rename_all` (8 naming rules), `skip`, `default`, `flatten`, `skip_serializing_if`, ...
- Understands `Option<T>` (optional fields) and generic types (`Vec<T>`, `HashMap<K, V>`, custom generics like `Page<T>` / `ApiResult<T>` with argument substitution)
- Extracts JSON request bodies, JSON responses and query parameters from handler signatures (`Json<T>` / `Query<T>` / `web::Json<T>` / `web::Query<T>`)
- Global `requestHeaders` from the config are applied to every endpoint (same keys as smart-doc)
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

| Field | Type | Default | Description |
| --- | --- | --- | --- |
| `projectName` | string | `"smart-doc"` | Project name, used in doc titles and output file names |
| `sourceRoots` | string[] | `["src"]` | Source roots; relative paths are resolved against the config file's directory |
| `framework` | string | `"auto"` | `axum` / `actix` / `custom` / `auto` |
| `serverUrl` | string | `"http://localhost:8080"` | Server address, used in OpenAPI servers |
| `baseUrl` | string | empty (falls back to `serverUrl`) | Base URL prefix for Postman request URLs |
| `outputDir` | string | `"target/smart-doc"` | Output directory |
| `formats` | string[] | `["markdown", "openapi"]` | `markdown` / `html` / `openapi` / `postman` |
| `exclude` | string[] | `[]` | Path fragments to exclude |
| `mock.useExampleTag` | bool | `true` | Prefer `@example` values when generating mocks |
| `mock.maxDepth` | number | `5` | Maximum depth for expanding nested structs |
| `requestHeaders` | array | `[]` | Global request headers applied to every endpoint; items use the smart-doc keys `name`, `type`, `desc`, `value`, `required` |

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
```

### Custom annotations (framework-agnostic, with `framework = "custom"` or `auto`)

```rust
/// Get user detail
#[smart_doc(method = "GET", path = "/users/{id}", tag = "User Management", since = "1.2.0")]
pub async fn get_user() {}
```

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

- axum: `Router::nest` path prefixes are not supported yet; `Path<T>` and header extractors are not extracted yet (JSON bodies, JSON responses and `Query<T>` parameters are)
- actix-web: `web::resource(...).route(...)` chained declarations are not supported yet
- Nested generic types inside another generic (e.g. `ApiResult<Page<User>>`) are not flattened recursively yet
- The `@ignore` tag is not wired into route extraction yet
- HTML output uses a built-in template; custom templates in `templates/` are not implemented yet

## License

Apache-2.0
