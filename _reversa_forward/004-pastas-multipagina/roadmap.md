# Plano das pastas multipágina

## 1. Resumo da abordagem

Estender páginas e instâncias existentes com localização de pasta dentro do perfil ativo.

## 2. Princípios aplicados

Reusar Store, bloqueios, transições e componentes do editor. Base em `_reversa_sdd/architecture.md` e adendos 001–003.

## 3. Decisões técnicas

- 🟢 IDs numéricos estáveis por perfil e por pasta. Índices continuam a representar a ordem visível.
- 🟢 Contexto raiz preservado. Páginas de pasta usam token com ID de pasta e página.
- 🟢 Retorno físico reservado no primeiro botão e controlado pelo host.

## 4. Premissas

Pastas planas. Reabertura começa na primeira página. Retorno à última página raiz selecionada.

## 5. Delta arquitetural

Modelo Rust e TypeScript, store, transições no backend, roteamento e editor.

## 6. Delta no modelo de dados

Ver data-delta.md.

## 7. Delta de contratos externos

Ver interfaces/navigation.md.

## 8. Plano de migração

Campo opcional ao ler perfis legados. Formato de contexto raiz continua aceito.

## 9. Riscos e mitigações

Páginas homônimas podem compartilhar posição física. Comparar localização completa para configurar, renderizar e concluir eventos de tecla.

## 10. Critério de pronto

Validação de armazenamento, IDs e navegação por testes Rust. Check e build do editor.

## 11. Histórico de alterações

2026-11-28 — Plano inicial.
