#!/bin/sh
# Paridad esencial TS vs Rust (sin benchmark, sin competencia)
set -u
RS="cargo run -q --manifest-path rust-transmutacion/Cargo.toml --"
check() { name="$1"; shift; out="$($@ 2>&1)"; code=$?; if [ $code -eq 0 ] && [ -n "$out" ]; then echo "OK $name: $(echo "$out" | head -1)"; else echo "FALLO $name codigo=$code"; fi; }
check "TS version" qwen --version
check "RS version" $RS --version
check "TS help" qwen --help
check "RS help" $RS --help
check "RS config" $RS --config
check "RS provider" $RS --provider
check "RS skills" $RS --skills
check "RS sessions" $RS --sessions
