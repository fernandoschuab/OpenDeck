# Adendo — Pasta direto na grade

Feature 005 · 2026-11-28 · Evolução de legado

## Vigência

Vigente desde 2026-11-28.

## Resumo da entrega

Arrastar Folder/Pasta cria a tecla e uma pasta com uma página no perfil. O inspetor permite nomear e abrir. Mover preserva a pasta e copiar cria uma pasta independente. Excluir a última referência elimina a pasta. Cinco ações concluídas.

## Impacto por artefato da extração

| Artefato | Seção | Tipo de impacto | Delta |
|---|---|---|---|
| `addenda/004-pastas-multipagina.md` | Resumo da entrega | regra-alterada | A tecla Folder ganha destino automático, com ID novo e catálogo persistido em conjunto. |
| `domain.md` | Glossário de Domínio | regra-alterada | Pasta vinculada é excluída quando some a última tecla. Pastas legadas compartilhadas e órfãs mantêm acesso. |
| `architecture.md` | Visão Geral Arquitetural | regra-nova | Copiar tecla duplica páginas, ações e imagens sob novo ID. Mover preserva a pasta. |
| `architecture.md` | Integrações Externas | delta-de-contrato-externo | Edições de instância devolvem delta da pasta. Exclusão valida os IDs de pasta autorizados. Contexto de plugin permanece vigente. |

## Regras sob vigilância

W001 e W002 em `_reversa_forward/005-pasta-direta/regression-watch.md`.

## Fontes

- `_reversa_forward/005-pasta-direta/requirements.md`
- `_reversa_forward/005-pasta-direta/actions.md`
- `_reversa_forward/005-pasta-direta/legacy-impact.md`
- `_reversa_forward/005-pasta-direta/progress.jsonl`
