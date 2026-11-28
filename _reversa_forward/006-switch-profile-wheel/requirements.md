# Switch Profile com seleção na roda

## 1. Resumo executivo
Substituir digitação por seletores de dispositivo e perfil. Usar a roda para navegar pelos perfis do dispositivo escolhido e pressionar para aplicar.

## 2. Contexto a partir do legado
Switch Profile é ação do Starter Pack. A arquitetura em `_reversa_sdd/architecture.md` e o adendo 002 descrevem roteamento de controles e transições.

## 3. Personas e cenários de uso
Operador alterna entre perfis por tarefa pelo Stream Deck Plus. Na tecla comum, configura destino fixo pelo inspetor.

## 4. Regras de negócio novas ou alteradas
Girar altera somente o destaque. Soltar depois de pressionar confirma a troca. A roda inicia no perfil ativo do dispositivo escolhido e percorre a lista ciclicamente.

## 5. Requisitos Funcionais
- RF01 Listar dispositivos conectados e perfis existentes, incluindo agrupados.
- RF02 Preservar a troca direta pela tecla comum e a configuração salva.
- RF03 Mostrar o perfil em destaque na faixa touch correspondente à roda.
- RF04 Confirmar somente um perfil existente e preservar a sincronização do editor.

## 6. Requisitos Não Funcionais
Reusar o catálogo e a transição de perfil. Manter UUID e configurações atuais da tecla comum. Destaque em memória.

## 7. Critérios de Aceitação
Girar nos dois sentidos mostra destinos distintos sem trocar perfil. Pressionar confirma o destino mostrado. Se só houver um perfil, girar continua nele. Perfis agrupados aparecem sem ambiguidade.

## 8. Prioridade MoSCoW
RF01 a RF04 obrigatórios.

## 9. Esclarecimentos
Mapeamentos antigos de giro deixam de acionar troca imediata nas rodas do host atualizado. À esquerda volta e à direita avança na lista.

## 10. Lacunas
Gesto físico e legibilidade no aparelho dependem de ensaio presencial.

## 11. Histórico de alterações
2026-11-28 — Requisitos iniciais.
