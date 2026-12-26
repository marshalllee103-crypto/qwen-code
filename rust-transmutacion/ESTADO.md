# Estado del puerto esencial

Hecho: CLI+Ollama, config, sesiones, herramientas, MCP, permisos, TUI.
Falta para puerto completo esencial: bucle de agente con tool-calling y streaming, proveedores/auth (OpenAI/Anthropic/Gemini/Qwen), subagentes/skills/hooks, memoria, sandbox/worktrees, SDK, IDE/desktop/web/chat, paridad de settings completa y pruebas de paridad contra TS.
Benchmark/fusión: después de completo, cada quien en su servidor 16 GB.

E2E bucle autónomo verificada: instrucción -> read_file (permisos) -> resultado -> respuesta ZORRO_RUST_42. Fallo inicial: tool-call textual no parseada por espacios en JSON; corregido.

E2E escritura/shell multiturno verificada: write_file con aprobación -> run_shell cat con aprobación -> LOBO_RUST_7. Fallo previo: dos tool-calls textuales; corregido text_tool_calls.

Persistencia/memoria E2E: dos invocaciones misma sesión + memoria .qwen/memory.md -> PUMA_RUST_3, TIGRE_RUST_9.

Skills/hooks/subagentes E2E: --skills lista, --subagent read_file -> ZORRO_RUST_42, hook pre-read_file.

Sandbox/worktrees E2E: SANDBOX_OK, worktree arena1 creado/listado/eliminado.

SDK E2E: examples/sdk.rs Agent::run -> SDK_RUST_OK.

Web/chat E2E curl: /health ok, / pagina, POST /api/chat -> WEB_RUST_OK. Faltan IDE/desktop y TLS remoto (interfaz pendiente).

Proveedor OpenAI-compatible integrado al bucle E2E local -> ZORRO_RUST_42; settings temperature/context.fileName. IDE/desktop/TLS faltantes.

IDE ACP E2E -> ACP_RUST_OK. TLS: interfaz TlsTransport documentada, sin enviar secretos sin TLS. Desktop/paridad completa faltantes.

TLS real rustls 0.21 (Apache-2.0/ISC/MIT) + webpki-roots (MPL-2.0) E2E https://example.com. Desktop/paridad faltantes.

Proveedor HTTPS conectado al bucle vía rustls; E2E https sin clave (example.com, sin SSE) + regresión local PROV_OK. Desktop/paridad faltantes.
