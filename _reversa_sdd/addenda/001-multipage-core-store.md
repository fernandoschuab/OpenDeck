# Adendo: Modelo de Dados e Persistência Multipágina (`001-multipage-core-store`)

> Identificador: `001-multipage-core-store`
> Data: `2026-11-27`
> Cenário: `legado`

## Vigência

Vigente desde 2026-11-27.

## Resumo da entrega

Implementado suporte estrutural a até `10` páginas independentes por perfil (`Page`, `Profile.pages`, `Context.page`, `ActionContext.page`), persistência híbrida retrocompatível em `DiskProfile`, persistência de página ativa em `DeviceConfig.selected_pages`, isolamento de diretórios `images/` por página e trava de página ativa em `update_image` (`10/10` ações concluídas, `6` testes unitários aprovados).

## Impacto por artefato da extração

| Artefato | Seção | Tipo de impacto | Delta |
|----------|-------|-----------------|-------|
| `_reversa_sdd/architecture.md` | `#1-visao-geral-arquitetural` | `delta-de-dados` | `Profile` passa a conter `pages: Vec<Page>` (`MAX_PAGES = 10`) e `DeviceConfig` persiste `selected_pages`. |
| `_reversa_sdd/domain.md` | `#rn-dom-04` | `regra-alterada` | `ActionContext` e `DiskActionContext` incluem `page: u8` mantendo leitura retrocompatível de contextos antigos como `page = 0`. |
| `_reversa_sdd/data-dictionary.md` | `#1-entidades-principais` | `delta-de-dados` | Adicionadas entidades `Page` e `DiskPage`; `Context` e `ActionContext` ganham campo `page`. |

## Regras sob vigilância

* `W001`, `W002` — ver `_reversa_forward/001-multipage-core-store/regression-watch.md`.

## Fontes

* `_reversa_forward/001-multipage-core-store/legacy-impact.md`
* `_reversa_forward/001-multipage-core-store/regression-watch.md`
* `_reversa_forward/001-multipage-core-store/requirements.md`
* `_reversa_forward/001-multipage-core-store/progress.jsonl`
