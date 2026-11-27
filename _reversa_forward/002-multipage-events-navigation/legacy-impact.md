# Legacy Impact: `002-multipage-events-navigation`

> Data: `2026-11-27`
> Política de edição: `allowLegacyEdits: true`, `allowedPaths: []` (liberação irrestrita)

| Arquivo afetado | Componente | Tipo | Severidade | Justificativa |
|-----------------|------------|------|------------|---------------|
| `src-tauri/src/shared.rs` | `shared_core` | `regra-nova` | MEDIUM | Registra ações nativas `opendeck.nextpage`, `opendeck.prevpage` e `opendeck.gotopage` em `CATEGORIES`. |
| `static/{next,prev,goto}-page.svg` | `frontend_ui` | `componente-novo` | LOW | Ícones padrão das ações nativas de paginação. |
| `src-tauri/src/events/outbound/will_appear.rs` | `events_protocol` | `regra-alterada` | MEDIUM | Ignora envio WebSocket para `plugin == "opendeck"`, propagando apenas aos filhos. |
| `src-tauri/src/store/profiles.rs` | `store` | `regra-nova` | HIGH | Reindexação segura em duas etapas de contextos e diretórios `images/` ao excluir ou reordenar páginas. |
| `src-tauri/src/events/frontend/profiles.rs` + `main.rs` | `events_frontend` | `contrato-novo` | HIGH | Expõe `get_selected_page`, `set_selected_page`, `create_page`, `delete_page`, `rename_page`, `reorder_pages`, `switch_page` e evento `"page_changed"`. |
| `src-tauri/src/events/outbound/{keypad,encoder}.rs` | `events_protocol` | `regra-nova` | MEDIUM | Executa ações nativas de paginação com *wrap-around* em teclas, encoders e ações compostas. |
| `src-tauri/src/elgato.rs` + `events/inbound/{devices,mod}.rs` | `hardware_watchers` | `regra-nova` | MEDIUM | Trata `TouchScreenSwipe` com limiar de `60px` e carrossel natural saturado em `0..N-1`. |

## Preservadas
* **RN-DOM-08** (`Multi Action` e `Toggle Action` mantêm execução sequencial e alternância)
* **RN-DOM-09** (`note_activity` descarta gesto que acorda dispositivo em repouso)

## Modificadas
* `elgato.rs` deixa de ignorar `TouchScreenSwipe` e passa a roteá-lo para `touchscreen_swipe`.
