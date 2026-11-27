# Legacy Impact: `001-multipage-core-store`

> Data: `2026-11-27`
> Política de edição: `allowLegacyEdits: true`, `allowedPaths: []` (liberação irrestrita)

| Arquivo afetado | Componente | Tipo | Severidade | Justificativa |
|-----------------|------------|------|------------|---------------|
| `src-tauri/src/shared.rs` | `shared_core` | `delta-de-dados` | HIGH | Introduz `Page`, `MAX_PAGES = 10`, `Context.page`, `ActionContext.page` (6 segmentos com parse retrocompatível de 5). |
| `src-tauri/src/store/simplified_profile.rs` | `store` | `delta-de-dados` | HIGH | `DiskProfile` híbrido (Página 0 na raiz + `pages` opcional) e `DiskActionContext` com `page` + fallback de imagens legadas. |
| `src-tauri/src/store/profiles.rs` | `store` | `regra-alterada` | HIGH | `DeviceConfig.selected_pages`, `get_selected_page`/`set_selected_page`, redimensionamento de todas as páginas e indexação de `get_slot` por `page`. |
| `src-tauri/src/events/frontend/instances.rs` | `events_frontend` | `regra-alterada` | MEDIUM | Diretório de imagens inclui `context.page`; `update_image` valida `selected_page`. |
| `src-tauri/src/events/frontend/profiles.rs` | `events_frontend` | `regra-alterada` | MEDIUM | `set_selected_profile`, `delete_profile` e `rename_profile` operam na página ativa e sincronizam `selected_pages`. |
| `src-tauri/src/events/inbound/devices.rs` | `events_protocol` | `regra-alterada` | MEDIUM | `register_device` e `deregister_device` emitem `willAppear`/`willDisappear` da página ativa. |
| `src-tauri/src/events/outbound/{keypad,encoder}.rs` | `events_protocol` | `regra-alterada` | MEDIUM | Preenchem `page` nos contextos gerados por eventos de hardware usando `get_selected_page`. |

## Diff Conceitual por Componente
`Profile` deixa de guardar um único conjunto de slots e passa a guardar `pages: Vec<Page>` (`1..=10`), preservando compatibilidade em disco com a Página `0` na raiz.

## Preservadas
* **RN-DOM-01** (Isolamento de propriedade por plugin em `inbound/mod.rs`)
* **RN-DOM-02** (Precedência de `image_override` / `text_override`)
* **RN-DOM-04** (Escrita atômica `.temp` → `.bak` → `.json`)

## Modificadas
* **RN-DOM-04 (extensão):** `DiskActionContext` e `ActionContext` passam a incluir `page: u8` mantendo leitura de formatos legados.
