# Plano — Cores de ícone e fundo

## 1. Resumo da abordagem
Adicionar tinta opcional por estado e seletor reutilizável com prévia local.

## 2. Princípios aplicados
Reusar ActionState, Store, canvas e caminho de atualização de imagem do host.

## 3. Decisões técnicas
- 🟢 Paleta Open Color do Different Project. HLS e Hex convertem para RGB de 8 bits.
- 🟢 Tinta é somada à imagem em renderização por máscara alfa. Cache de imagem e máscara por fonte e tamanho.
- 🟢 Fundo da faixa fica sob layout nativo. Ícone principal recebe PNG transparente tingido quando aplicável.
- 🟢 O host faz patch de um campo de ActionState e salva uma vez.

## 4. Premissas
Transparência é representada pelo literal CSS correspondente no fundo. O hardware tem fundo físico preto.

## 5. Delta arquitetural
Editor integra seletor compartilhado, canvas aplica tinta e host compõe a faixa.

## 6. Delta no modelo de dados
Ver data-delta.md.

## 7. Delta de contratos externos
Ver interfaces/appearance.md.

## 8. Plano de migração
Campo opcional lido como ausente em estados existentes.

## 9. Riscos e mitigações
Prévia independente do estado persistido. Atualizações atrasadas preservam contexto e estado atuais. Layouts usam fundo por baixo de seus elementos.

## 10. Critério de pronto
Testes de conversão, composição e armazenamento. Check/build Deno e teste de interface.

## 11. Histórico
2026-11-28 — Plano inicial.
