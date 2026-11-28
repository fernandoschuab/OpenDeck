# Adendo — Switch Profile com seleção na roda

Feature 006 · 2026-11-28 · Evolução de legado

## Vigência

Vigente desde 2026-11-28.

## Resumo da entrega

Switch Profile oferece seletores com dispositivos conectados e perfis existentes. Nas teclas, pressionar aplica o destino configurado. Na roda, girar exibe o perfil em destaque na faixa touch e pressionar confirma. Cinco ações concluídas.

## Impacto por artefato da extração

| Artefato | Seção | Tipo de impacto | Delta |
|---|---|---|---|
| `architecture.md` | Visão Geral Arquitetural | componente-novo | O host mantém a prévia do encoder por contexto e renderiza o nome do perfil na faixa touch. |
| `architecture.md` | Integrações Externas | regra-alterada | Na roda, giro troca o destaque e pressão confirma destino existente. Switch Profile mantém o UUID. |
| `domain.md` | Glossário de Domínio | regra-nova | O inspetor lista dispositivos e perfis do dispositivo escolhido, incluindo perfis agrupados. |
| `state-machines.md` | Ciclo de Vida de Perfil e Visibilidade de Instâncias | delta-de-contrato-externo | A troca programática aplica o perfil no host e emite profile_selected para atualizar o editor. |

## Regras sob vigilância

W001 e W002 em `_reversa_forward/006-switch-profile-wheel/regression-watch.md`.

## Fontes

- `_reversa_forward/006-switch-profile-wheel/requirements.md`
- `_reversa_forward/006-switch-profile-wheel/actions.md`
- `_reversa_forward/006-switch-profile-wheel/legacy-impact.md`
- `_reversa_forward/006-switch-profile-wheel/progress.jsonl`
