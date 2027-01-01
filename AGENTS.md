# AGENTS.md

Guidelines for AI coding agents working in this repository. Follow these conventions when adding features, fixing bugs, or modifying docs. The project is open source: **everything in the repository must be written in English** — source code, comments, CLI text, generated output, docs, commit messages and PR descriptions.

## Project Overview

smart-doc-rust generates API documentation for Rust web projects. It statically parses source code with `syn` (no compilation, no nightly required) and outputs Markdown / HTML / OpenAPI 3.0 / Postman Collection.

Pipeline:

```
Scanner -> ast/comment/attribute/serde_attr -> SymbolTable -> FrameworkAdapter -> ApiDoc -> Generator
(scan)        (syntax & comment extraction)       (resolution)    (route extraction)  (model)   (output)
```

## Repository Layout

```
crates/
  smart-doc-core/       Config, documentation model (ApiDoc/Api/Field/Schema/TypeRef), Error/Result
  smart-doc-parser/     syn-based scanner, doc comments + @tags, attribute macros, serde attributes, AST summaries
  smart-doc-resolver/   SymbolTable (StructDef/EnumDef -> Schema), syn::Type -> TypeRef, generics, module paths
  smart-doc-framework/  FrameworkAdapter trait + axum / actix / custom adapters
  smart-doc-generator/  Markdown / HTML / OpenAPI / Postman renderers
  smart-doc-mock/       Sample JSON generation from Schema
  smart-doc-cli/        Package `smart-doc-cli`, binary `cargo-smart-doc` (`cargo smart-doc ...`)
examples/               axum-demo and actix-demo (excluded from the workspace, never compiled by cargo test)
templates/, tests/      Reserved for custom templates and integration tests
```

## Crate Dependency Rules

Keep the dependency graph acyclic and minimal. Allowed directions:

- `core` — no internal dependencies
- `parser` -> `core`
- `resolver` -> `core`, `parser`
- `framework` -> `core`, `parser`, `resolver`
- `mock` -> `core`
- `generator` -> `core`, `mock`
- `cli` -> everything above

Do not add internal dependencies that break this layering. Third-party dependencies must be declared once in the root `Cargo.toml` under `[workspace.dependencies]` and inherited with `.workspace = true` in crate manifests.

## Build & Test

```bash
cargo build                       # must produce zero warnings
cargo test                        # all tests must pass
make doc-examples                 # regenerate both example docs
make check-example check-actix    # docs completeness checks must pass
```

The project uses Rust edition 2024. `Cargo.lock` is committed; never edit it by hand.

## Coding Conventions

### Language

- English only: doc comments, inline comments, error messages, CLI output, test fixtures, generated document labels.
- Before finishing any change, verify no CJK characters were introduced:

  ```bash
  grep -rnP "[\x{4e00}-\x{9fff}]" --exclude-dir=target --exclude-dir=.git --exclude-dir=.idea .
  ```

### Rust style

- Match the surrounding code's naming, comment density and idioms before introducing new patterns.
- Public items get `///` doc comments; comments explain *why*, not *what*.
- Library crates must not panic on bad input: return `smart_doc_core::Result<T>` / `Error`. `unwrap()`/`expect()` are acceptable only in tests.
- Prefer struct update syntax (`..Default::default()`) when building model structs in tests.
- Keep `smart_doc_core::model` free of generator- or framework-specific fields; it is the shared contract consumed by every generator.

### Tests

- Unit tests live in a `#[cfg(test)] mod tests` block in the same file and are written in English.
- Parse test fixtures with `syn::parse_str` / `syn::parse_quote!`; do not add fixture files unless an integration test requires them.
- Every behavior change must add or update a test. Assert on user-visible output strings (markdown text, OpenAPI JSON, diff/check messages) when modifying generators or the CLI.
- Keep the full suite green: `cargo test` must pass before finishing.

### Framework adapters

- Implement the `FrameworkAdapter` trait: `name()`, a cheap text-based `matches()` (no full AST walk), and `extract()`.
- Register new adapters in `adapter_for()` and in `AutoAdapter`.
- Reuse `parse_path_variables()` for path templates and `fill_doc_meta()` to apply `@param` / `@since` / `@deprecated` tags and `#[deprecated]`.
- Leave `// TODO:` comments for intentionally deferred extraction (e.g. nest prefixes, request body inference).

### Document model and generators

- A `Schema` is either a struct (`fields`) or an enum (`enum_values`); optional fields come from `Option<T>` (`TypeRef::is_option()`).
- Map `serde` attributes in the resolver, not in generators: generators only read the already-resolved `ApiDoc`.
- Generated document labels (headings, table headers, "Yes"/"No", "Deprecated", ...) are user-facing English text; keep Markdown, HTML and OpenAPI wording consistent.

### CLI (`crates/smart-doc-cli`)

- Subcommands are defined in `src/cli.rs`, dispatched in `src/main.rs`, implemented in `src/commands.rs`. Pure logic (checks, diffs, pipeline) belongs in `check.rs` / `diff.rs` / `pipeline.rs` so it can be unit tested.
- `--config` is a global option; do not redefine it per subcommand.
- Commands return `Result<bool>`: `Ok(false)` means a gate failed and the process exits non-zero (used by `check` and `diff` for CI).
- Never write business logic into `main.rs`; keep it a thin dispatcher.
- `generate` must update the baseline snapshot (`smart-doc-snapshot.json`); `diff` must never overwrite it.

### Examples and Makefile

- Example projects under `examples/` demonstrate realistic framework idioms and must keep passing `check` (every endpoint, model and field documented).
- Wire example-related Makefile targets up in pairs: `doc-<name>`, `check-<name>`, `diff-<name>`, `serve-<name>`, `watch-<name>`, and include them in `doc-examples` / `all`.

## Commit & PR Conventions

- Conventional Commits, in English: `feat: ...`, `fix: ...`, `docs: ...`, `chore: ...`, `refactor: ...`, `test: ...`.
- **One commit per PR**: a PR branch must contain exactly one commit on top of the base branch. If the branch has multiple commits, squash them into a single commit before opening the PR (e.g. `git rebase -i <base>` or `git reset --soft <base> && git commit`), then push with `git push --force-with-lease`. The commit message follows Conventional Commits and matches the PR title.
- **PR description is mandatory**: never open a PR with an empty description. The description must be in English and include at least these sections:
  - `## Summary` — what changed and why
  - `## Verification` — how it was verified (commands run and their results)

## Pre-Commit Checklist

1. `cargo build` — zero warnings.
2. `cargo test` — all tests pass.
3. `make doc-examples` and `make check-example check-actix` — succeed, generated docs read correctly.
4. CJK grep above — no matches.
5. README / CLI help updated if user-facing behavior changed.
