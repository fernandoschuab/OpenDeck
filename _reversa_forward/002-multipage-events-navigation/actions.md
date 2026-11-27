# Actions: Eventos, Comandos e Navegação Multipágina

> Identificador: `002-multipage-events-navigation`
> Data: `2026-11-27`
> Roadmap: `_reversa_forward/002-multipage-events-navigation/roadmap.md`

## Resumo

| Métrica | Valor |
|---------|-------|
| Total de ações | 10 |
| Paralelizáveis (`[//]`) | 4 |
| Maior cadeia de dependência | 5 |

## Fase 1, Preparação

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T001 | Criar ícones SVG/PNG para `next-page`, `prev-page` e `goto-page` em `static/opendeck/` e registrar as ações `opendeck.nextpage`, `opendeck.prevpage` e `opendeck.gotopage` em `CATEGORIES` (`shared.rs`) | - | `[//]` | `src-tauri/src/shared.rs` | 🟢 | [X] |
| T002 | Proteger `will_appear` e `will_disappear` em `events/outbound/will_appear.rs` para ignorar envio WebSocket quando `instance.action.plugin == "opendeck"`, propagando apenas aos `children` caso existam | - | `[//]` | `src-tauri/src/events/outbound/will_appear.rs` | 🟢 | [X] |

## Fase 2, Testes

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T003 | Criar funções puras e testes unitários para cálculo de navegação (`wrap-around` em ações/mostradores vs clamp em `swipe` com filtro `|dx| >= 60 && |dx| > |dy|`) | T001 | `[//]` | `src-tauri/src/events/frontend/profiles.rs` | 🟢 | [X] |

## Fase 3, Núcleo

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T004 | Implementar helpers de mutação e reindexação em duas passadas (`create_page`, `delete_page`, `rename_page`, `reorder_pages` atualizando contextos e diretórios `images/`) com testes unitários em `store/profiles.rs` | T001 | `[//]` | `src-tauri/src/store/profiles.rs` | 🟢 | [X] |
| T005 | Implementar `switch_page` (ciclo `save_profile_now` → `willDisappear` → `clear_screen` → `set_selected_page` → `willAppear` → emit `"page_changed"`) e comandos Tauri `get_selected_page`, `set_selected_page`, `create_page`, `delete_page`, `rename_page` e `reorder_pages` | T002, T003, T004 | - | `src-tauri/src/events/frontend/profiles.rs` | 🟢 | [X] |
| T006 | Registrar os 6 novos comandos Tauri de paginação na macro `tauri::generate_handler![]` em `main.rs` | T005 | - | `src-tauri/src/main.rs` | 🟢 | [X] |

## Fase 4, Integração

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T007 | Interceptar `opendeck.nextpage`, `opendeck.prevpage` e `opendeck.gotopage` em `events/outbound/keypad.rs` (no `key_up` direto, em `Multi Action` e em `Toggle Action`, liberando `locks` antes de `switch_page` e emitindo `show_alert` em destino inválido) | T005 | - | `src-tauri/src/events/outbound/keypad.rs` | 🟢 | [X] |
| T008 | Interceptar `opendeck.nextpage`, `opendeck.prevpage` e `opendeck.gotopage` em `events/outbound/encoder.rs` (`dial_rotate` com *wrap-around* e `dial_press` `"dialUp"`), liberando `locks` antes de `switch_page` | T005 | - | `src-tauri/src/events/outbound/encoder.rs` | 🟢 | [X] |
| T009 | Adicionar `TouchscreenSwipePayload` e handler `touchscreen_swipe` em `events/inbound/devices.rs` + `events/inbound/mod.rs`, conectando `DeviceStateUpdate::TouchScreenSwipe` em `elgato.rs` | T005 | - | `src-tauri/src/elgato.rs` | 🟢 | [X] |

## Fase 5, Polimento

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T010 | Atualizar `set_selected_profile` e `register_device`/`deregister_device` para restaurar `selected_page` do perfil alvo e emitir `"page_changed"` em sincronia com a troca de perfil | T006, T007, T008, T009 | - | `src-tauri/src/events/frontend/profiles.rs` | 🟢 | [X] |

## Notas de execução

9 testes unitários aprovados em `cargo test` (`9 passed; 0 failed`).

## Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-27 | Versão inicial gerada por `/reversa-to-do` | reversa |
| 2026-11-27 | Todas as 10 ações concluídas via `/reversa-coding` | reversa |
