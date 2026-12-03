# Roadmap do editor visual de Simulate Input

## 1. Resumo da abordagem

Manter o Property Inspector do Starter Pack e o formato RON. Usar o WebSocket do painel para conversar com o parser Rust.

## 2. Princípios aplicados

Isolamento por contexto e persistência atual de configurações. Ações só executam em gatilhos do plugin.

## 3. Decisões técnicas

- 🟢 Compartilhar o parser entre execução e validação do editor. Serializar os mesmos tokens após alterações visuais.
- 🟢 Expor as teclas da versão compilada do Enigo e aceitar variantes Unicode e numéricas.
- 🟢 Usar controles HTML nativos, abas acessíveis, tipos agrupados e operações de lista por botão.

## 4. Premissas

Aplicar configurações válidas por gatilho com confirmação no próprio painel. Sequências existentes de teclas continuam como passos individuais, pois o RON guarda a execução e não os agrupamentos visuais.

## 5. Delta arquitetural

O inspector de Simulate Input, ancorado em `_reversa_sdd/architecture.md#1-visão-geral-arquitetural`, passa a pedir análise e geração de sequências ao Starter Pack.

## 6. Delta no modelo de dados

Permanecem as quatro strings RON opcionais. Rascunhos e identidade dos cartões ficam no painel.

## 7. Delta de contratos externos

Operações do inspector em [interfaces/editor.md](interfaces/editor.md).

## 8. Plano de migração

Perfis existentes abrem diretamente. O campo só é regravado ao aplicar, com as demais configurações preservadas.

## 9. Riscos e mitigações

| Risco | Impacto | Mitigação |
|---|---|---|
| Divergência entre analisadores | Alto | Reuso do decoder de execução |
| Rascunho sobrescrever sequência válida | Alto | Bloqueio de Aplicar até validação |
| Seleção de tecla variar por plataforma | Médio | Catálogo fornecido pelo plugin compilado |

## 10. Critério de pronto

Cobertura local de ida e volta para todos os tokens, verificação do painel em WebKitGTK ou navegador de teste e sync da feature.

## 11. Histórico de alterações

Versão inicial em 2026-12-03.
