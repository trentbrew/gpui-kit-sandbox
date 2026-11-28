default:
    @just --list

run:
    cargo run

run-fast:
    cargo run --features gpui-fast

check:
    cargo check --all-targets

fmt:
    cargo fmt
