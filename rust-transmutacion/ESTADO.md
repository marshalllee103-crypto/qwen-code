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
6. MCP: transporte HTTP/SSE, OAuth MCP, prompts/resources completos
7. Sandbox por namespaces/contenedor y políticas de red
8. Subagentes paralelos, Agent Teams/Arena, workflows dinámicos
9. Memoria automática, compresión de contexto y sesiones con branching
10. Pruebas de paridad automatizadas contra TS y benchmark/fusión final

Reglas: Rust y C++ por defecto, pesos intactos, benchmark tras completo en servidores 16 GB.
