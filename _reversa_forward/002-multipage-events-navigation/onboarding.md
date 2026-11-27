# Onboarding: Eventos, Comandos e Navegação Multipágina

> Identificador: `002-multipage-events-navigation`
> Data: `2026-11-27`

## Como validar esta entrega

1. **Executar testes unitários do backend:**
   ```bash
   cd src-tauri && cargo test
   ```
   Verifique a aprovação dos testes de:
   - Cálculo de página destino com *wrap-around* (`nextpage`/`prevpage`) vs saturado (`swipe`).
   - Validação de limiar horizontal `|dx| >= 60 && |dx| > |dy|` para `TouchscreenSwipe`.
   - Reindexação de `ActionContext`, `state.image` e diretórios `images/` após `delete_page` e `reorder_pages`.

2. **Testar comandos e navegação em modo dev (após integração ou via DevTools console):**
   ```bash
   deno task tauri dev
   ```
   No console DevTools da janela principal, teste chamadas diretas:
   ```js
   await window.__TAURI__.core.invoke("create_page", { device: "<device_id>", name: "Áudio" });
   await window.__TAURI__.core.invoke("set_selected_page", { device: "<device_id>", page: 0 });
   ```
   Confirme que plugins conectados recebem `willDisappear` e `willAppear` nos logs (`~/.local/share/opendeck/logs/`).
