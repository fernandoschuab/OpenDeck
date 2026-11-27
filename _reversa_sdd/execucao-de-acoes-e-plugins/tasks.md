# Tasks: Execução de Ações e Plugins (`execucao-de-acoes-e-plugins`)

| ID | Tarefa | Origem no Legado | Pronto quando | Confidência |
|----|--------|------------------|---------------|-------------|
| T-AP-01 | Servidor WebSocket e filas de registro | `src-tauri/src/events/mod.rs`, `plugins/mod.rs` | Plugins e PIs conectam e drenam filas | 🟢 |
| T-AP-02 | Autenticação e roteamento inbound/outbound | `src-tauri/src/events/inbound/mod.rs`, `outbound/keypad.rs` | Eventos roteados apenas ao proprietário | 🟢 |
| T-AP-03 | Webserver HTTP com shims de PI | `src-tauri/src/plugins/webserver.rs` | `window.open` e `fetch` funcionam dentro de `iframe` | 🟢 |
