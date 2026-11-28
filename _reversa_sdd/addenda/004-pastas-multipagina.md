# Adendo — Pastas com várias páginas

Feature 004 · 2026-11-28 · Evolução de legado

## Vigência

Vigente desde 2026-11-28.

## Resumo da entrega

O editor cria e gerencia pastas de um nível dentro de um perfil. Cada pasta tem de uma a dez páginas. A ação Open Folder abre a primeira página no perfil atual. A tecla de retorno em todas as páginas leva à página raiz de origem. Cinco ações de implementação e validação concluídas.

## Impacto por artefato da extração

| Artefato | Seção | Tipo de impacto | Delta |
|---|---|---|---|
| `architecture.md` | Visão Geral Arquitetural | delta-de-dados | Perfil persiste seu catálogo de pastas. Cada pasta tem seus próprios IDs de página. |
| `architecture.md` | Integrações Externas | delta-de-contrato-externo | Contexto de ações em pasta usa `f<pasta>-<página>` no segmento da página. Formato da raiz permanece. |
| `domain.md` | Glossário de Domínio | regra-nova | Pasta na grade contém ações e páginas. Agrupamento de perfis por barra continua com seu comportamento atual. |
| `state-machines.md` | Ciclo de Vida de Perfil e Visibilidade de Instâncias | regra-alterada | Troca de página, abertura e retorno usam localização completa. Perfil muda para sua raiz ao ser selecionado. |
| `architecture.md` | Visão Geral Arquitetural | componente-novo | Editor ganhou gerenciador de pastas e reaproveita a barra de páginas. |

## Regras sob vigilância

W001 e W002 em `_reversa_forward/004-pastas-multipagina/regression-watch.md`.

## Fontes

- `_reversa_forward/004-pastas-multipagina/requirements.md`
- `_reversa_forward/004-pastas-multipagina/actions.md`
- `_reversa_forward/004-pastas-multipagina/legacy-impact.md`
- `_reversa_forward/004-pastas-multipagina/progress.jsonl`
