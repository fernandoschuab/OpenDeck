# Adendo: Interface Visual e Sincronização Multipágina (`003-multipage-frontend-ui`)

> Identificador: `003-multipage-frontend-ui`
> Data: `2026-11-27`
> Cenário: `legado`

## Vigência

Vigente desde 2026-11-27.

## Resumo da entrega

Sincronizada interface SvelteKit/TypeScript com modelo multipágina (`Context.ts`, `Profile.ts`), criada barra de paginação `PageBar.svelte` abaixo de `DeviceView.svelte`, implementado filtro de `<iframe>` por página ativa + seletor nativo para `opendeck.gotopage` em `PropertyInspectorView.svelte`, sincronização em tempo real via evento `"page_changed"` e traduções `en`/`pt_BR` (`10/10` ações concluídas).

## Impacto por artefato da extração

| Artefato | Seção | Tipo de impacto | Delta |
|----------|-------|-----------------|-------|
| `_reversa_sdd/architecture.md` | `#4-dividas-tecnicas-identificadas` | `regra-alterada` | Dívida #2 mitigada: `PropertyInspectorView.svelte` agora filtra `<iframe>`s pela página ativa. |
| `_reversa_sdd/data-dictionary.md` | `#1-entidades-principais` | `delta-de-dados` | Tipos TS `Context` e `Profile` (`Page`) espelham exatamente o backend Rust. |

## Regras sob vigilância

* `W005` — ver `_reversa_forward/003-multipage-frontend-ui/regression-watch.md`.

## Fontes

* `_reversa_forward/003-multipage-frontend-ui/legacy-impact.md`
* `_reversa_forward/003-multipage-frontend-ui/regression-watch.md`
* `_reversa_forward/003-multipage-frontend-ui/requirements.md`
* `_reversa_forward/003-multipage-frontend-ui/progress.jsonl`
