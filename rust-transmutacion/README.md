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

Regla: Rust y C++ por defecto (ver QWEN.md). Módulo config: settings.json esencial (model.name, ui.theme, general.approvalMode), fusión usuario<workspace<env, --config imprime la efectiva.

Módulo sesiones: JSONL en .qwen/sessions/<id>.jsonl, --sessions lista, --resume <id> reanuda; contexto con regla Rust y C++.

Módulo herramientas: read_file/list_dir/write_file/edit_file/grep/run_shell confinados al workspace, --tool read|ls|grep|shell.

Módulo MCP: servidor JSON-RPC stdio (--mcp-serve) initialize/tools-list/tools-call y cliente call_server.

Módulo permisos: modos default/plan/auto-edit/yolo/auto, reglas duras permissions.allow/ask/deny, --permission <tool> <detalle>.

Módulo TUI: --tui, render ANSI, /help /config /sessions /quit. Ver ESTADO.md.

Módulo agente: --agent <prompt>, streaming /api/chat, tool-calling con permisos, máx 5 turnos.

Módulo proveedor: OpenAI-compatible por OPENAI_BASE_URL/OPENAI_MODEL/OPENAI_API_KEY (solo entorno, redactado), Ollama local por defecto, --provider. HTTPS remoto requiere TLS (interfaz pendiente).

Lenguaje por defecto: Rust + C++ (sistema en Rust).
