# Regression Watch: `002-multipage-events-navigation`

> Feature: `002-multipage-events-navigation`

| ID | Origem | Regra esperada após mudança | Tipo de verificação | Sinal de violação |
|----|--------|-----------------------------|---------------------|-------------------|
| W003 | `_reversa_sdd/domain.md#rn-dom-09` | `touchscreen_swipe` verifica `device_sleep::note_activity` antes de trocar página | `presença` | Deslize em tela dormindo muda de página |
| W004 | `_reversa_sdd/domain.md#rn-dom-08` | `Multi Action` e `Toggle Action` suportam `opendeck.{nextpage,prevpage,gotopage}` sem deadlock de `RwLock` | `presença` | Travamento ao acionar navegação dentro de Multi Action |

## Histórico de re-extrações

## Arquivadas
