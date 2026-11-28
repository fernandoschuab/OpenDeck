# Ações da feature 004

## Resumo

5 ações, cadeia de dependência T001–T005.

## Preparação

Integrada à execução das ações seguintes.

## Testes

Integrada à execução das ações seguintes.

## Núcleo

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T001 | Persistir pastas e preservar contextos da raiz | — | — | src-tauri/src/store/simplified_profile.rs | 🟢 | [X] |
| T002 | Navegar por localização completa e editar páginas | T001 | — | src-tauri/src/events/frontend/profiles.rs | 🟢 | [X] |

## Integração

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T003 | Rotear hardware, imagens e plugins por localização | T002 | — | src-tauri/src/events/outbound/keypad.rs | 🟢 | [X] |
| T004 | Integrar grade, barra, inspetor e controles de pasta | T002, T003 | — | src/components/DeviceView.svelte | 🟢 | [X] |

## Polimento

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T005 | Validar regressões com testes Rust e check/build Deno | T001–T004 | — | src-tauri/src/shared.rs | 🟢 | [X] |

## Notas de execução

- Rust: 12 testes aprovados. Os novos cobrem ida e volta da seleção, IDs e imagens de duas pastas no round trip do perfil e navegação por destino estável após reordenação.
- Deno: check sem erros ou avisos e build aprovado. Vite emitiu avisos sobre exports na combinação atual de Svelte/SvelteKit e tamanho de chunk.
- Chromium com dispositivo e IPC simulados: criação, vínculo, ativação de atalho, inclusão, renomeação e reordenação de páginas, retorno e exclusão de pasta. Revisão visual a 1040 × 845.
- Sem validação em dispositivo físico.
