# smart-doc-rust development and example Makefile
#
# Common targets:
#   make test            run all tests
#   make doc-example     generate axum example docs (examples/axum-demo)
#   make doc-actix       generate actix-web example docs (examples/actix-demo)
#   make doc-examples    generate docs for all examples
#   make all             test + doc-examples

BIN          := target/debug/cargo-smart-doc
AXUM_CONFIG  := examples/axum-demo/smart-doc.toml
ACTIX_CONFIG := examples/actix-demo/smart-doc.toml
AXUM_OUT     := target/smart-doc-demo
ACTIX_OUT    := target/smart-doc-demo-actix

# Optional: make doc-example FORMATS="markdown html" to limit output formats
FORMAT_ARGS := $(if $(FORMATS),$(foreach f,$(FORMATS),--format $(f)),)

.PHONY: all build test doc-example doc-axum doc-actix doc-examples \
        check-example check-actix diff-example diff-actix \
        serve-example serve-actix watch-example watch-actix clean-docs

all: test doc-examples

build:
	cargo build -p smart-doc-cli

test:
	cargo test

# ---- axum example ----
# Generate example docs (markdown / html / openapi / postman) and update the baseline snapshot
doc-example: build
	$(BIN) generate --config $(AXUM_CONFIG) --output-dir $(AXUM_OUT) $(FORMAT_ARGS)
	@echo "axum example docs output directory: $(AXUM_OUT)"

doc-axum: doc-example

# Check documentation completeness of the example
check-example: build
	$(BIN) check --config $(AXUM_CONFIG)

# Detect compatibility changes against the baseline snapshot (does not regenerate)
diff-example: build
	$(BIN) diff --config $(AXUM_CONFIG) --baseline $(AXUM_OUT)/smart-doc-snapshot.json

# Start the axum example documentation server: http://127.0.0.1:9000
serve-example: build
	$(BIN) serve --config $(AXUM_CONFIG) --port 9000

# Watch the axum example sources and regenerate docs automatically
watch-example: build
	$(BIN) watch --config $(AXUM_CONFIG)

# ---- actix-web example ----
# Generate actix-web example docs and update the baseline snapshot
doc-actix: build
	$(BIN) generate --config $(ACTIX_CONFIG) --output-dir $(ACTIX_OUT) $(FORMAT_ARGS)
	@echo "actix-web example docs output directory: $(ACTIX_OUT)"

# Check documentation completeness of the actix-web example
check-actix: build
	$(BIN) check --config $(ACTIX_CONFIG)

# Detect compatibility changes for the actix-web example (does not regenerate)
diff-actix: build
	$(BIN) diff --config $(ACTIX_CONFIG) --baseline $(ACTIX_OUT)/smart-doc-snapshot.json

# Start the actix-web example documentation server: http://127.0.0.1:9001
serve-actix: build
	$(BIN) serve --config $(ACTIX_CONFIG) --port 9001

# Watch the actix-web example sources and regenerate docs automatically
watch-actix: build
	$(BIN) watch --config $(ACTIX_CONFIG)

# ---- common ----
# Generate docs for all examples
doc-examples: doc-example doc-actix

# Remove example docs output
clean-docs:
	rm -rf $(AXUM_OUT) $(ACTIX_OUT)
