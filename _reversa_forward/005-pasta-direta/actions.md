# Ações — pasta direta

## Resumo
Cinco ações em sequência.

## Núcleo

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T001 | Criar e duplicar pastas com o slot | — | — | src-tauri/src/events/frontend/instances.rs | 🟢 | [X] |
| T002 | Excluir pasta sem referência e proteger conteúdo | T001 | — | src-tauri/src/events/frontend/profiles.rs | 🟢 | [X] |

## Integração

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T003 | Integrar criação e exclusão na grade | T002 | — | src/components/DeviceView.svelte | 🟢 | [X] |
| T004 | Simplificar inspetor e preservar pastas antigas | T003 | — | src/components/PropertyInspectorView.svelte | 🟢 | [X] |

## Polimento

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|---|---|---|---|---|---|---|
| T005 | Verificar regressões em Rust, Deno e navegador | T004 | — | src-tauri/src/events/frontend/folder_keys.rs | 🟢 | [X] |

## Notas de execução

- Rust: 15 testes aprovados. Três novos cobrem alocação de ID, referências antigas e cópia de ações, imagens e configurações de página.
- Deno: check sem erros ou avisos. Build aprovado com avisos do bundler.
- Editor: teste Chromium com IPC simulado aprovou criação por arraste, renomear/abrir, nova página, copiar/mover, cancelar/confirmar exclusão, chaves compartilhadas, exclusão de página raiz e acesso a pasta legada. Revisão visual a 1040 × 845.
- Validação em hardware físico pendente.
