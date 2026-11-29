set windows-shell := ["pwsh.exe", "-NoLogo", "-Command"]

cli := "toth-cli"

# List all recipes
default:
    @just --list

ensure-tools:
    cargo install

check:
    cargo check --workspace --all-targets

clippy *args:
    cargo clippy --workspace --all-targets {{args}} -- -D warnings

fmt-check:
    cargo fmt --all -- --check

fmt:
    cargo fmt --all

# Clippy + format check
lint: clippy fmt-check
    @echo "✅ Lint OK"

# Usage: just build [--release]
build *args:
    cargo build --workspace {{args}}

# Usage: just test [--release]
test *args:
    cargo test --workspace {{args}}

# Run CLI. Usage: just run [args]
run *args:
    cargo run -p {{cli}} -- {{ if args == "" { "--help" } else { args } }}

clean:
    cargo clean
