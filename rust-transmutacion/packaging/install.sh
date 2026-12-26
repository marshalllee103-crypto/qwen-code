#!/bin/sh
set -e
cargo build --release --manifest-path rust-transmutacion/Cargo.toml
install -Dm755 rust-transmutacion/target/release/qwen-code-rust "$HOME/.local/bin/qwen-code-rust"
install -Dm644 rust-transmutacion/packaging/qwen-code-rust.desktop "$HOME/.local/share/applications/qwen-code-rust.desktop"
echo instalado
