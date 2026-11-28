# Ações — Switch Profile

## Resumo
Cinco ações em sequência.

## Núcleo

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T001 | Selecionar perfil existente e sincronizar o editor | — | — | src-tauri/src/events/frontend/profiles.rs | 🟢 | [X] |
| T002 | Percorrer perfis e renderizar o destaque na roda | T001 | — | src-tauri/src/profile_picker.rs | 🟢 | [X] |

## Integração

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T003 | Integrar giro, confirmação e faixa touch | T002 | — | src-tauri/src/events/outbound/encoder.rs | 🟢 | [X] |
| T004 | Substituir digitação por seletores no inspetor | T001, T003 | — | src/components/SwitchProfileInspector.svelte | 🟢 | [X] |

## Polimento

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T005 | Validar o comportamento e atualizar instruções | T001–T004 | — | README.md | 🟢 | [X] |

## Notas de execução

- Rust: 18 testes aprovados. Três novos cobrem rotação, confirmação e renderização na faixa.
- Deno: check sem erros ou avisos. Build passou com avisos do bundler.
- Chromium com IPC simulado: seletores, grupos, configurações salvas, inspetor da roda e sincronização do perfil selecionado sem troca duplicada. Revisão visual em 1090 × 850.
- Sem teste físico de giro e pressão.
