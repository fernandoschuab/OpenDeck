# Adendo — Editor de Simulate Input

Feature 009 · 2026-12-03 · Evolução de legado

## Vigência

Vigente desde 2026-12-03.

## Resumo da entrega

Simulate Input dispõe de construtor visual para teclado, mouse e diagnóstico e do editor RON. As duas abas compartilham a sequência de cada gatilho. Quatro ações concluídas.

## Impacto por artefato da extração

| Artefato | Seção | Tipo | Delta |
|---|---|---|---|
| [architecture.md](../architecture.md#1-visão-geral-arquitetural) | Visão Geral Arquitetural | componente-novo | O Property Inspector inclui construtor visual e edição direta de RON. |
| [architecture.md](../architecture.md#3-integrações-externas) | Integrações Externas | delta-de-contrato-externo | Mensagens do inspector consultam as teclas e convertem RON e tokens pelo Starter Pack. O idioma fornece uma extensão OpenDeck de registro. |
| [domain.md](../domain.md#2-regras-de-negócio-confirmadas-e-inferidas) | Regras de Negócio | regra-alterada | A sequência editada é aplicada por gatilho após validação. Rascunho inválido preserva a sequência válida durante a inspeção. |
| [code-analysis.md](../code-analysis.md#8-módulo-starterpack_plugin) | Starter Pack | regra-alterada | A conversão reaproveita o parser do executor. Erros de simulação são encaminhados ao inspector. |

## Regras sob vigilância

W001 e W002 em [regression-watch.md](../../_reversa_forward/009-editor-simulate-input/regression-watch.md).

## Fontes

- `_reversa_forward/009-editor-simulate-input/requirements.md`
- `_reversa_forward/009-editor-simulate-input/legacy-impact.md`
- `_reversa_forward/009-editor-simulate-input/progress.jsonl`
