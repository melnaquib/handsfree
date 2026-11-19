.PHONY: help build test test-ui quality-gate dev deploy clean

help:
	@echo "Available commands:"
	@echo "  make build         - Build all servers"
	@echo "  make test          - Run all tests"
	@echo "  make test-ui       - Run UI-automation tests (REMOTE TEST MACHINE ONLY)"
	@echo "  make quality-gate  - Run format, clippy, and tests"
	@echo "  make dev           - Start development server with hot reload"
	@echo "  make deploy        - Deploy to production"
	@echo "  make clean         - Clean build artifacts"

build:
	cargo build --release

test:
	cargo test --all-features

# UI-automation tests are #[ignore]d so test/quality-gate skip them.
# They drive the real desktop: run only on the remote test machine.
test-ui:
	cargo test --all-features -- --ignored

quality-gate:
	cargo fmt --check
	cargo clippy -- -D warnings
	cargo test --all-features

dev:
	@echo "Starting development server..."
	@echo "Use: cargo pmcp dev --server <name>"

deploy:
	@echo "Deploying to production..."
	@echo "Use: cargo pmcp deploy --server <name> --target lambda"

clean:
	cargo clean
