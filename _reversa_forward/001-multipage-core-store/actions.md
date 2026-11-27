# Actions: Modelo de Dados e Persistência Multipágina

> Identificador: `001-multipage-core-store`
> Data: `2026-11-27`
> Roadmap: `_reversa_forward/001-multipage-core-store/roadmap.md`

## Resumo

| Métrica | Valor |
|---------|-------|
| Total de ações | 10 |
| Paralelizáveis (`[//]`) | 3 |
| Maior cadeia de dependência | 5 |

## Fase 1, Preparação

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T001 | Definir constante `MAX_PAGES = 10`, struct `Page`, atualizar `Profile` (`pages: Vec<Page>`) e incluir `page: u8` em `Context` e `ActionContext` (com `Display` de 6 segmentos e `FromStr` retrocompatível de 5 e 6 segmentos) | - | - | `src-tauri/src/shared.rs` | 🟢 | [X] |

## Fase 2, Testes

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T002 | Adicionar testes unitários em `shared.rs` validando `Display`/`FromStr` de `ActionContext` (5 segmentos legados → `page = 0`, 6 segmentos novos, perfis com `/` e rejeição de `page >= 10`) | T001 | `[//]` | `src-tauri/src/shared.rs` | 🟢 | [X] |

## Fase 3, Núcleo

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T003 | Atualizar `DiskActionContext` (`page: u8` com parse de 3/5 e 4/6 segmentos), criar `DiskPage` e adaptar `DiskProfile` para esquema híbrido (Página `0` na raiz + `pages` opcional limitado a `MAX_PAGES`) com fallback de imagem legada na Página `0` | T001 | `[//]` | `src-tauri/src/store/simplified_profile.rs` | 🟢 | [X] |
| T004 | Atualizar `ProfileStores` (`get_profile_store_mut` redimensionando/limpando todas as `pages` e inicializando layouts de encoders em cada página, além de `all_from_plugin` iterando sobre `store.value.pages`) | T001, T003 | - | `src-tauri/src/store/profiles.rs` | 🟢 | [X] |
| T005 | Estender `DeviceConfig` e `DeviceStores` com `selected_pages: HashMap<String, u8>`, métodos `get_selected_page` (com clamp `0..pages.len()`) e `set_selected_page`, sincronizando chaves em `delete_profile` e `rename_profile` | T004 | - | `src-tauri/src/store/profiles.rs` | 🟢 | [X] |
| T006 | Adaptar `get_slot` e `get_slot_mut` em `store/profiles.rs` para indexar `store.value.pages.get(context.page as usize)` retornando erro controlado se `page` estiver fora dos limites | T005 | - | `src-tauri/src/store/profiles.rs` | 🟢 | [X] |

## Fase 4, Integração

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T007 | Incluir `context.page` em `instance_images_dir` e validar `selected_page` junto de `selected_profile` em `events::frontend::instances::update_image` | T006 | `[//]` | `src-tauri/src/events/frontend/instances.rs` | 🟢 | [X] |
| T008 | Adaptar leituras e iterações de perfil ativo em `events/frontend/profiles.rs` e `events/inbound/devices.rs` para operar sobre a página selecionada (`get_selected_page`) | T006 | - | `src-tauri/src/events/frontend/profiles.rs` | 🟢 | [X] |
| T009 | Adaptar construtores de `Context` e `ActionContext` em `events/outbound/keypad.rs` e `events/outbound/encoder.rs` para preencher `page` usando `get_selected_page` do dispositivo/perfil ativo | T006 | - | `src-tauri/src/events/outbound/keypad.rs` | 🟢 | [X] |

## Fase 5, Polimento

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T010 | Adicionar testes unitários de roundtrip JSON em `simplified_profile.rs` (perfil legado 1 página sem `"pages"`, perfil multipágina `1..3` e truncamento seguro acima de `MAX_PAGES`) | T003, T008, T009 | - | `src-tauri/src/store/simplified_profile.rs` | 🟢 | [X] |

## Notas de execução

6 testes unitários executados em `cargo test` (`shared::tests` e `store::simplified_profile::tests`), todos aprovados (`6 passed; 0 failed`).

## Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-27 | Versão inicial gerada por `/reversa-to-do` | reversa |
| 2026-11-27 | Todas as 10 ações concluídas via `/reversa-coding` | reversa |
