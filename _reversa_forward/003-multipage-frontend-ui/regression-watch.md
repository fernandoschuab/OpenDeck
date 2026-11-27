# Regression Watch: `003-multipage-frontend-ui`

> Feature: `003-multipage-frontend-ui`

| ID | Origem | Regra esperada após mudança | Tipo de verificação | Sinal de violação |
|----|--------|-----------------------------|---------------------|-------------------|
| W005 | `_reversa_sdd/architecture.md#4-dividas-tecnicas-identificadas` | `PropertyInspectorView.svelte` monta `<iframe>` apenas das instâncias de `profile.pages[selectedPage]` | `presença` | Iframes duplicados de páginas inativas no DOM |

## Histórico de re-extrações

## Arquivadas
