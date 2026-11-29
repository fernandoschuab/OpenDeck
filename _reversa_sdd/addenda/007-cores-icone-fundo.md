# Adendo — Cores de ícone e fundo

Feature 007 · 2026-11-28 · Evolução de legado

## Vigência

Vigente desde 2026-11-28.

## Resumo da entrega

Cada estado da ação tem controles de cor para ícone e fundo. O seletor contém 130 cores da paleta Open Color, controles HLS, Hex e prévia durante a edição. Cinco ações concluídas.

## Impacto por artefato da extração

| Artefato | Seção | Tipo de impacto | Delta |
|---|---|---|---|
| [architecture.md](../architecture.md#1-visão-geral-arquitetural) | Visão Geral Arquitetural | componente-novo | Editor usa seletor compartilhado com paleta e edição HLS/Hex. |
| [architecture.md](../architecture.md#2-diagramas-c4-e-modelo-de-dados) | Diagramas C4 e Modelo de Dados | delta-de-dados | `ActionState.icon_colour` é opcional. O fundo usa o campo já persistido. |
| [architecture.md](../architecture.md#1-visão-geral-arquitetural) | Visão Geral Arquitetural | delta-de-contrato-externo | O IPC de aparência grava um campo por aplicação e pode transportar o PNG do ícone para renderizar o encoder. |
| [architecture.md](../architecture.md#3-integrações-externas) | Integrações Externas | regra-alterada | A faixa renderiza o fundo abaixo do layout e usa a cor no ícone principal quando presente. |
| [domain.md](../domain.md#2-regras-de-negócio-confirmadas-e-inferidas) | Regras de Negócio Confirmadas e Inferidas | regra-alterada | A tinta preserva a fonte e o alfa do ícone. Aplicar persiste a cor escolhida e Cancelar descarta o rascunho. |

## Regras sob vigilância

W001, W002 e W003 em [regression-watch.md](../../_reversa_forward/007-cores-icone-fundo/regression-watch.md).

## Fontes

- `_reversa_forward/007-cores-icone-fundo/requirements.md`
- `_reversa_forward/007-cores-icone-fundo/actions.md`
- `_reversa_forward/007-cores-icone-fundo/legacy-impact.md`
- `_reversa_forward/007-cores-icone-fundo/progress.jsonl`
