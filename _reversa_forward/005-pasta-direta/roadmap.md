# Plano da pasta direta

## 1. Resumo da abordagem
Estender as operações existentes de slot usando o catálogo multipágina do perfil.

## 2. Princípios aplicados
Manter Store e locks do OpenDeck. Preservar o protocolo de ações e usar o adendo 004 como base.

## 3. Decisões técnicas
- 🟢 Preservar UUID interno e esquema. Criar ou duplicar pasta, associar tecla e persistir no mesmo lock.
- 🟢 Preservar IDs das páginas na cópia. Endereçar as ações copiadas pelo novo ID de pasta e copiar suas imagens locais.
- 🟢 Conferir referências após remoção. Exigir autorização dos IDs das pastas com conteúdo a excluir.

## 4. Premissas
O idioma atual sugere o nome padrão. Pastas sem tecla ficam no gerenciador; atalhos legados sem destino ainda podem vinculá-las.

## 5. Delta arquitetural
Comandos de instância devolvem o delta de catálogo junto com a ação. Exclusões voltam à raiz se a pasta ativa desaparecer.

## 6. Delta no modelo de dados
Ver data-delta.md.

## 7. Delta de contratos externos
Ver interfaces/folder-keys.md.

## 8. Plano de migração
Leitura direta de perfis antigos. Preservar as referências compartilhadas e órfãs existentes.

## 9. Riscos e mitigações
Referências duplicadas e edição concorrente exigem verificação dentro do lock. Falha ao copiar ou salvar reverte a alteração e preserva o conteúdo de origem.

## 10. Critério de pronto
Testes Rust, check/build Deno e fluxo de interface simulado.

## 11. Histórico de alterações
2026-11-28 — Plano inicial.
