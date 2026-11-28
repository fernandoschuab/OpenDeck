# Plano — Switch Profile

## 1. Resumo da abordagem
Usar o host para listar perfis e para a navegação nativa pela roda. Manter a tecla comum no Starter Pack.

## 2. Princípios aplicados
Manter UUID e Store. Reusar o renderizador da faixa e a transição de perfil documentados em `_reversa_sdd/architecture.md`.

## 3. Decisões técnicas
- 🟢 Inspetor integrado com seletores nativos e validação de contexto.
- 🟢 Seleção temporária isolada por contexto, com lista exclusiva do dispositivo alvo.
- 🟢 Layout da faixa mostra nome e grupo. Rotação não executa troca.
- 🟢 Seleção programática aplica o perfil existente e sincroniza o editor após sucesso.

## 4. Premissas
Pressão confirma ao soltar, igual aos outros atos do encoder. Configuração salva de dispositivo e tecla mantém significado.

## 5. Delta arquitetural
Nova lógica no host e inspetor Svelte. Sem mudança de UUID do plugin.

## 6. Delta no modelo de dados
Ver data-delta.md.

## 7. Delta de contratos externos
Ver interfaces/profile-picker.md.

## 8. Plano de migração
Nenhuma regravação exigida. Configurações antigas continuam legíveis.

## 9. Riscos e mitigações
Destino renomeado, excluído ou desconectado é revalidado. Rotação múltipla avança pelo número de cliques. Destaque é descartado quando o contexto do controle muda.

## 10. Critério de pronto
Testes Rust, check/build Deno e navegação simulada no inspetor.

## 11. Histórico de alterações
2026-11-28 — Plano inicial.
