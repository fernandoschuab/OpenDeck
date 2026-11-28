# Ações — pasta direta

## Resumo
Cinco ações em sequência.

## Núcleo

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T001 | Criar e duplicar pastas com o slot | — | — | src-tauri/src/events/frontend/instances.rs | 🟢 | [ ] |
| T002 | Excluir pasta sem referência e proteger conteúdo | T001 | — | src-tauri/src/events/frontend/profiles.rs | 🟢 | [ ] |

## Integração

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T003 | Integrar criação e exclusão na grade | T002 | — | src/components/DeviceView.svelte | 🟢 | [ ] |
| T004 | Simplificar inspetor e preservar pastas antigas | T003 | — | src/components/PropertyInspectorView.svelte | 🟢 | [ ] |

## Polimento

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T005 | Verificar regressões em Rust, Deno e navegador | T004 | — | src-tauri/src/events/frontend/folder_keys.rs | 🟢 | [ ] |
