.PHONY: build run release clean check fmt lint test doc

build:
	cargo build

run:
	cargo run

release:
	cargo build --release

clean:
	cargo clean

check:
	cargo check

fmt:
	cargo fmt

lint:
	cargo clippy -- -D warnings

test:
	cargo test

doc:
	cargo doc --open
