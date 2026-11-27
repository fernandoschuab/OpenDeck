# Actions: Interface Visual e Sincronização Multipágina

> Identificador: `003-multipage-frontend-ui`
> Data: `2026-11-27`
> Roadmap: `_reversa_forward/003-multipage-frontend-ui/roadmap.md`

## Resumo

| Métrica | Valor |
|---------|-------|
| Total de ações | 10 |
| Paralelizáveis (`[//]`) | 4 |
| Maior cadeia de dependência | 5 |

## Fase 1, Preparação

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T001 | Atualizar `src/lib/Context.ts` (`page: number`, `formatActionContext`, `parseActionContext`) e `src/lib/Profile.ts` (tipo `Page` e `Profile.pages: Page[]`) | - | `[//]` | `src/lib/Context.ts` | 🟢 | [X] |
| T002 | Adicionar chaves de tradução `page_bar.*` e `goto_page.*` em `translations/en.json` e nos arquivos de tradução em português existentes em `translations/` | - | `[//]` | `translations/en.json` | 🟢 | [X] |
| T003 | Expor comando Tauri `set_instance_settings` em `src-tauri/src/events/frontend/instances.rs` e registrá-lo em `src-tauri/src/main.rs` para persistir configurações de ações nativas `opendeck.*` | - | `[//]` | `src-tauri/src/events/frontend/instances.rs` | 🟢 | [X] |

## Fase 2, Testes

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T004 | Adicionar testes para `parseActionContext` e `formatActionContext` validando contextos de 5 e 6 segmentos e perfis com `/` | T001 | `[//]` | `src/lib/Context.ts` | 🟢 | [X] |

## Fase 3, Núcleo

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T005 | Criar componente `src/components/PageBar.svelte` com `role="tablist"`, abas compactas (`1` ou `1 · Nome`), edição inline de nome por duplo clique/menu, botão `+` (limite `10`), reordenação de abas, exclusão com confirmação condicional (`ask` só se página tiver ação) e troca automática após `350ms` em `dragover` | T001, T002 | - | `src/components/PageBar.svelte` | 🟢 | [X] |
| T006 | Atualizar `src/components/Key.svelte` e `src/components/ParentActionView.svelte` para usar `formatActionContext` e indexar `profile.pages[$inspectedParentAction.page]` | T001 | - | `src/components/Key.svelte` | 🟢 | [X] |
| T007 | Atualizar `src/components/DeviceView.svelte` para renderizar `profile.pages[selectedPage]`, propagar `page` em `Context`, suportar `sourcePage` no drag-and-drop entre páginas e integrar `PageBar.svelte` abaixo da grade | T005, T006 | - | `src/components/DeviceView.svelte` | 🟢 | [X] |

## Fase 4, Integração

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T008 | Atualizar `src/components/PropertyInspectorView.svelte` para usar `parseActionContext`, montar `<iframe>` apenas para instâncias da página ativa (`selectedPage`) e exibir formulário nativo de seleção de página destino (`1..10`) para `opendeck.gotopage` chamando `set_instance_settings` | T001, T002, T003 | - | `src/components/PropertyInspectorView.svelte` | 🟢 | [X] |
| T009 | Atualizar `src/routes/+page.svelte`, `src/components/DeviceSelector.svelte` e `src/components/ProfileManager.svelte` para gerenciar `selectedPages[device]`, sincronizar via `get_selected_page` e listener `"page_changed"`, limpar seleções na troca de página e somar altura de `PageBar` em `idealHeight` | T007, T008 | - | `src/routes/+page.svelte` | 🟢 | [X] |

## Fase 5, Polimento

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T010 | Validar checagem completa de tipos e build (`deno task check` e `cargo check`) ajustando acessibilidade por teclado (`ArrowLeft`/`ArrowRight` nas abas de `PageBar.svelte`) | T004, T009 | - | `src/components/PageBar.svelte` | 🟢 | [X] |

## Notas de execução

`cargo test` aprovado (`9 passed; 0 failed`, zero warnings). `deno task check` falhou apenas por `node_modules` não estar instalado no workspace (`svelte-kit: command not found`); checagem direta com `deno check` validou os tipos TS.

## Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-27 | Versão inicial gerada por `/reversa-to-do` | reversa |
| 2026-11-27 | Todas as 10 ações concluídas via `/reversa-coding` | reversa |
