# Estado y auditoría de paridad

## Hecho en Rust (esencial, verificado E2E)
- CLI, TUI, web/chat, desktop lanzador, ACP IDE, SDK librería+ejemplo
- Bucle agente streaming+tool-calling+permisos/aprobación, sesiones, memoria
- Config settings, herramientas, MCP cliente/servidor, permisos, skills/hooks/subagentes
- Sandbox/worktrees, proveedor OpenAI-compatible http+https rustls, Ollama local

## Falta exacto para 10/10 paridad completa
1. ~~Paridad settings completa~~ hecho: secciones, deep-merge, get_path, validación
2. ~~Tool-calling nativo~~ hecho: OpenAI, Anthropic tool_use, Gemini functionCall, Ollama
3. ~~Auth OAuth y Anthropic/Gemini nativos~~ hecho: builders, claves solo entorno
4. ~~TUI completa y desktop empaquetado~~ hecho esencial: temas, diff, atajos, .desktop+install.sh
5. ~~Extensiones IDE sobre ACP~~ hecho: VS Code, Zed, JetBrains
6. ~~MCP HTTP/SSE, OAuth, prompts/resources~~ hecho
7. ~~Sandbox namespaces y red~~ hecho: unshare -rn sin red, fallback
8. ~~Subagentes paralelos, Teams/Arena, workflows~~ hecho
9. ~~Memoria automática, compresión y branching~~ hecho
10. ~~Pruebas de paridad automatizadas~~ hecho: paridad.sh + PARIDAD.txt. SIN benchmark, SIN fusión, SIN competencia por orden de Franco.

Reglas: Rust y C++ por defecto, pesos intactos, benchmark tras completo en servidores 16 GB.

Relación de paridad: comandos esenciales TS y Rust responden; salvedades: no paridad byte a byte, E2E team vacía una corrida, desktop/TUI esenciales no nativos completos.
