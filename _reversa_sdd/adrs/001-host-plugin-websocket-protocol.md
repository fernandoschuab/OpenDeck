# ADR-001: Protocolo Host-Plugin via WebSocket + Servidor HTTP Local

* **Status:** Aceito (inferido do código-fonte e manifestos) 🟡
* **Contexto:** Plugins do ecossistema Elgato Stream Deck são processos independentes (binários nativos, Node.js ou Windows via Wine) e possuem Property Inspectors em HTML/JS.
* **Decisão:** O host Rust abre servidor WebSocket em `127.0.0.1:PORT_BASE` (a partir de `57116`) e servidor HTTP estático em `127.0.0.1:(PORT_BASE + 2)` injetando shims de `window.open` e `fetch` para PIs em `<iframe>`.
* **Alternativas consideradas:** IPC proprietário ou FFI direto (exigiria reescrever todos os plugins existentes).
* **Consequências:** Compatibilidade ampla com `.streamDeckPlugin` existentes; requer validação estrita de `ActionContext` e `127.0.0.1` no backend.
