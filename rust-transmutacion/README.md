# Transmutación a Rust (copia)

Copia de QwenLM/qwen-code, rama rust-transmutacion.
Codespaces 4 núcleos/16 GB sin pagar (cuota gratuita): Rust, Qwen Code npm, Ollama qwen2.5-coder:7b.

Uso:
ollama serve &
OPENAI_BASE_URL=http://127.0.0.1:11434/v1 OPENAI_API_KEY=ollama OPENAI_MODEL=qwen2.5-coder:7b qwen
cargo run --manifest-path rust-transmutacion/Cargo.toml -- Explica-este-repositorio

Alcance: primera piedra funcional, no el puerto completo del monorepo TypeScript.
CLI en src/main.rs sin dependencias; cliente Ollama /api/generate.
Siguientes módulos: config, sesiones, herramientas, MCP, permisos y TUI con pruebas de paridad.
