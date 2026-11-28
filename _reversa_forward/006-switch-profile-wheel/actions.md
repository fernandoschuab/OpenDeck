# Ações — Switch Profile

## Resumo
Cinco ações em sequência.

## Núcleo

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T001 | Selecionar perfil existente e sincronizar o editor | — | — | src-tauri/src/events/frontend/profiles.rs | 🟢 | [ ] |
| T002 | Percorrer perfis e renderizar o destaque na roda | T001 | — | src-tauri/src/profile_picker.rs | 🟢 | [ ] |

## Integração

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T003 | Integrar giro, confirmação e faixa touch | T002 | — | src-tauri/src/events/outbound/encoder.rs | 🟢 | [ ] |
| T004 | Substituir digitação por seletores no inspetor | T001, T003 | — | src/components/SwitchProfileInspector.svelte | 🟢 | [ ] |

## Polimento

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T005 | Validar o comportamento e atualizar instruções | T001–T004 | — | README.md | 🟢 | [ ] |
