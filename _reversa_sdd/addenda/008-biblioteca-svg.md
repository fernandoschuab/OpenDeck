# Adendo — Biblioteca SVG

Feature 008 · 2026-11-28 · Evolução de legado

## Vigência

Vigente desde 2026-11-28.

## Resumo da entrega

O editor de aparência ganhou biblioteca local de SVGs com coleções, importação em lote, pesquisa, prévia e aplicação. Quatro ações concluídas.

## Impacto por artefato da extração

| Artefato | Seção | Tipo | Delta |
|---|---|---|---|
| [architecture.md](../architecture.md#1-visão-geral-arquitetural) | Visão Geral Arquitetural | componente-novo | O seletor da biblioteca fica no editor de aparência. |
| [architecture.md](../architecture.md#2-diagramas-c4-e-modelo-de-dados) | Diagramas C4 e Modelo de Dados | delta-de-dados | O catálogo local guarda SVGs e IDs estáveis. Cada ação mantém sua própria imagem aplicada. |
| [architecture.md](../architecture.md#1-visão-geral-arquitetural) | Visão Geral Arquitetural | delta-de-contrato-externo | O IPC lê, modifica e aplica ícones da biblioteca. O app usa os mesmos caminhos de perfil e dispositivo. |
| [domain.md](../domain.md#2-regras-de-negócio-confirmadas-e-inferidas) | Regras de Negócio | regra-alterada | A imagem aplicada preserva cor, fundo e escala e sobrevive à exclusão na biblioteca. |

## Regras sob vigilância

W001, W002 e W003 em [regression-watch.md](../../_reversa_forward/008-biblioteca-svg/regression-watch.md).

## Fontes

- `_reversa_forward/008-biblioteca-svg/requirements.md`
- `_reversa_forward/008-biblioteca-svg/legacy-impact.md`
- `_reversa_forward/008-biblioteca-svg/progress.jsonl`
