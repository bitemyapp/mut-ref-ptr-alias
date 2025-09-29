.PHONY: test
test:
	@echo "Adding miri"
	rustup component add miri
	@echo "Running tests..."
	cargo +nightly miri test
