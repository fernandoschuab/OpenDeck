# Legacy Impact: `003-multipage-frontend-ui`

> Data: `2026-11-27`
> Política de edição: `allowLegacyEdits: true`, `allowedPaths: []` (liberação irrestrita)

| Arquivo afetado | Componente | Tipo | Severidade | Justificativa |
|-----------------|------------|------|------------|---------------|
| `src/lib/{Context,Profile}.ts` | `frontend_ui` | `delta-de-dados` | HIGH | Espelha `Context.page`, `Profile.pages` e fornece `formatActionContext`/`parseActionContext`. |
| `src/components/PageBar.svelte` | `frontend_ui` | `componente-novo` | HIGH | Barra de paginação (`1..10`), nome opcional, reordenação, exclusão condicional e hover `350ms` em drag-and-drop. |
| `src/components/{DeviceView,Key,ParentActionView}.svelte` | `frontend_ui` | `regra-alterada` | HIGH | Indexam `profile.pages[selectedPage]` e propagam `page` em contextos e drag-and-drop entre páginas. |
| `src/components/PropertyInspectorView.svelte` | `frontend_ui` | `regra-alterada` | HIGH | Limita `<iframe>` à página ativa e renderiza seletor nativo para `opendeck.gotopage` via `set_instance_settings`. |
| `src/routes/+page.svelte`, `DeviceSelector.svelte`, `ProfileManager.svelte` | `frontend_ui` | `regra-alterada` | MEDIUM | Gerenciam `selectedPages`, escutam `"page_changed"`, limpam seleções e ajustam `idealHeight`. |
| `src-tauri/src/events/frontend/instances.rs`, `main.rs` | `events_frontend` | `contrato-novo` | LOW | Expõe `set_instance_settings` para ações nativas. |
| `translations/{en,pt_BR}.json` | `frontend_ui` | `regra-nova` | LOW | Adiciona chaves `page_bar.*` e `goto_page.*`. |

## Preservadas
* Renderização `<canvas>` 1:1 em `Key.svelte` + `rendererHelper.ts`
* Comunicação `postMessage` com `<iframe>` de Property Inspectors

## Modificadas
* `PropertyInspectorView.svelte` passa a montar apenas instâncias da página ativa em vez de todas as instâncias do perfil.
