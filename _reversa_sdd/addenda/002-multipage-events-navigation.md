# Adendo: Eventos, Comandos e Navegação Multipágina (`002-multipage-events-navigation`)

> Identificador: `002-multipage-events-navigation`
> Data: `2026-11-27`
> Cenário: `legado`

## Vigência

Vigente desde 2026-11-27.

## Resumo da entrega

Implementado motor completo de troca e gerenciamento de páginas: ciclo `willDisappear`/`clear_screen`/`willAppear`/evento `"page_changed"`, 6 comandos Tauri (`get_selected_page`, `set_selected_page`, `create_page`, `delete_page`, `rename_page`, `reorder_pages`) com reindexação atômica de imagens em duas etapas, ações nativas `opendeck.{nextpage,prevpage,gotopage}` (com *wrap-around*) e gesto `TouchScreenSwipe` em `elgato.rs` (`10/10` ações, `9` testes aprovados).

## Impacto por artefato da extração

| Artefato | Seção | Tipo de impacto | Delta |
|----------|-------|-----------------|-------|
| `_reversa_sdd/architecture.md` | `#1-visao-geral-arquitetural` | `contrato-novo` | Adicionados 6 comandos Tauri de paginação e evento `"page_changed"`. |
| `_reversa_sdd/domain.md` | `#rn-dom-08` | `regra-nova` | Ações nativas `opendeck.{nextpage,prevpage,gotopage}` operam diretamente em teclado, encoders e ações compostas. |

## Regras sob vigilância

* `W003`, `W004` — ver `_reversa_forward/002-multipage-events-navigation/regression-watch.md`.

## Fontes

* `_reversa_forward/002-multipage-events-navigation/legacy-impact.md`
* `_reversa_forward/002-multipage-events-navigation/regression-watch.md`
* `_reversa_forward/002-multipage-events-navigation/requirements.md`
* `_reversa_forward/002-multipage-events-navigation/progress.jsonl`
