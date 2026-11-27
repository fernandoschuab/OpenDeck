# Regression Watch: `001-multipage-core-store`

> Feature: `001-multipage-core-store`

| ID | Origem | Regra esperada após mudança | Tipo de verificação | Sinal de violação |
|----|--------|-----------------------------|---------------------|-------------------|
| W001 | `_reversa_sdd/domain.md#rn-dom-04` | `DiskProfile` preserva Página 0 na raiz (`keys`, `sliders`, `infobars`) omitindo `pages` quando há 1 página e lê contextos legados como `page = 0` | `presença` | Quebra de compatibilidade com perfis antigos |
| W002 | `_reversa_sdd/domain.md#rn-dom-01` | `ActionContext` inclui `page` garantindo unicidade entre páginas e mantendo validação `instance.action.plugin == uuid` | `redação` | Sobrescrita de estados entre páginas distintas |

## Histórico de re-extrações

## Arquivadas
