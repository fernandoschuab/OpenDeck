# Ações — Cores de ícone e fundo

## Resumo
Cinco ações com dependências explícitas.

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T001 | Adicionar tinta opcional e confirmação por campo | — | — | src-tauri/src/events/frontend/instances.rs | 🟢 | [x] |
| T002 | Compor tinta e fundo na grade e no encoder | T001 | — | src/lib/rendererHelper.ts | 🟢 | [x] |
| T003 | Construir seletor comum Paleta, HLS e Hex | T001 | — | src/components/ActionColorPicker.svelte | 🟢 | [x] |
| T004 | Integrar rascunho e commit no editor | T002, T003 | — | src/components/InstanceEditor.svelte | 🟢 | [x] |
| T005 | Validar salvamento, renderização e interface | T004 | — | src-tauri/src/encoder_layouts.rs | 🟢 | [x] |
