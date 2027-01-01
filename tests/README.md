# tests

Cross-crate integration tests and fixtures directory (reserved).

Unit tests currently live inside each crate's `src` modules (`#[cfg(test)]`).
Planned integration tests:

- `tests/fixtures/`: sample projects to parse (axum / actix-web)
- End-to-end tests: full pipeline verification
  `Scanner -> SymbolTable -> collect_apis -> generate_all`
