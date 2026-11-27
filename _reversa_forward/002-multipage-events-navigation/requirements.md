# Requirements: Eventos, Comandos e Navegação Multipágina

> Identificador: `002-multipage-events-navigation`
> Data: `2026-11-27`
> Pasta da extração reversa: `_reversa_sdd/`
> Confidência: 🟢 CONFIRMADO, 🟡 INFERIDO, 🔴 LACUNA / DÚVIDA

## 1. Resumo executivo

Esta entrega implementa o motor de navegação, gerenciamento de páginas e ciclo de vida de eventos sobre o modelo multipágina criado na feature `001-multipage-core-store`. O usuário passa a alternar páginas diretamente pelo dispositivo físico — por ações nativas de avançar, voltar ou ir para uma página específica, mostradores rotativos ou gesto de deslize horizontal na faixa sensível ao toque — além de expor comandos de criação, exclusão, renomeação e reordenação de páginas para a interface visual.

## 2. Contexto a partir do legado

| Fonte | Trecho relevante | Confidência |
|-------|------------------|-------------|
| `n/a (modo greenfield: _reversa_sdd/ vazio)` | Depende diretamente das estruturas `Page`, `Context.page` e `DeviceConfig.selected_pages` especificadas em `001-multipage-core-store`. | 🟢 |

## 3. Personas e cenários de uso

| Persona | Objetivo | Cenário-chave |
|---------|----------|---------------|
| Criador de conteúdo ao vivo | Mudar de página no equipamento físico sem abrir a janela do computador | Pressiona botão "Próxima Página" (ciclando da última para a primeira) ou desliza o dedo na faixa sensível ao toque e os botões mudam imediatamente. |
| Usuário organizador de perfis | Criar novas páginas, reordenar ou remover páginas obsoletas de um perfil | Adiciona uma segunda página vazia, move páginas de ordem e exclui uma página antiga mantendo as demais íntegras. |
| Plugin conectado ao controlador | Receber notificações exatas de visibilidade das instâncias ao trocar de página | Ao sair da página `0` para a página `1`, recebe eventos de saída das ações da página `0` e eventos de entrada das ações da página `1`. |

## 4. Regras de negócio novas ou alteradas

1. **RN-01:** Ao alternar da página `A` para a página `B` dentro de um perfil (ou ao remover a página atualmente visível), o sistema envia evento de desaparecimento (`willDisappear`) para todas as instâncias e sub-ações da página `A`, limpa o visor físico, atualiza a página ativa persistida, envia evento de aparecimento (`willAppear`) para todas as instâncias da página `B` e notifica a janela principal para redesenhar os ícones. 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: nova
2. **RN-02:** O sistema oferece comandos de gerenciamento por perfil para consultar página ativa, selecionar página, criar nova página (até o máximo de `10`), renomear página, reordenar páginas e excluir página (mantendo sempre no mínimo `1` página no perfil). 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: nova
3. **RN-03:** Sempre que uma página é excluída ou reordenada, o sistema reindexa os campos de página de todos os contextos das instâncias afetadas e renomeia seus respectivos diretórios de imagens customizadas em disco sem colisão temporária. 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: nova
4. **RN-04:** O catálogo nativo de ações internas inclui três ações de paginação — *Próxima Página*, *Página Anterior* e *Ir para Página* — compatíveis com teclas, pontos de toque, mostradores rotativos e ações compostas (*Multi Action*); *Próxima Página*, *Página Anterior* e o giro de mostrador ciclam nas extremidades (*wrap-around*: da página `N-1` volta para `0` e da `0` vai para `N-1`). 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: nova
5. **RN-05:** Em dispositivos equipados com faixa sensível ao toque (*touchstrip*), o gesto de deslize horizontal (*swipe*) com deslocamento horizontal mínimo de `60` pixels e superior ao deslocamento vertical segue direção de carrossel natural (direita para esquerda avança página; esquerda para direita recua página) travando nos limites `0` e `N-1` sem ciclar. 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: nova

## 5. Requisitos Funcionais

| ID | Requisito | Prioridade | Critério de aceite | Confidência |
|----|-----------|------------|--------------------|-------------|
| RF-01 | Executar transição completa de ciclo de vida (`willDisappear` na página antiga, limpeza de tela, gravação de `selected_page`, `willAppear` na nova página e evento de sincronização para a janela principal) ao trocar de página | Must | Plugins recebem `willDisappear` apenas da página anterior e `willAppear` da página nova; visor físico e janela visual exibem a nova página em sincronia. | 🟢 |
| RF-02 | Expor comandos para adicionar página vazia (respeitando teto de `10`), renomear página, reordenar páginas e excluir página (impedindo exclusão quando restar `1` página) | Must | Criar página em perfil com `10` páginas falha com mensagem clara; excluir página em perfil com `1` página é recusado; reordenar preserva a página selecionada acompanhando seu conteúdo. | 🟢 |
| RF-03 | Reindexar contextos de instâncias (incluindo ações filhas) e diretórios de imagens em disco usando renomeação segura em duas etapas ao remover ou reordenar páginas | Must | Após excluir a página `1` ou trocar as páginas `0` e `1` de posição, todas as instâncias exibem contextos atualizados e imagens preservadas sem perda. | 🟢 |
| RF-04 | Disponibilizar ações nativas *Próxima Página* (com *wrap-around*), *Página Anterior* (com *wrap-around*) e *Ir para Página* (por índice alvo) com suporte a tecla, ação composta e mostrador rotativo | Must | Acionar *Próxima Página* na última página leva à página `0`; acionar com janela minimizada na bandeja altera a página física imediatamente. | 🟢 |
| RF-05 | Detectar gesto de deslize horizontal na faixa sensível ao toque (`|dx| >= 60` pixels e `|dx| > |dy|`) avançando página em deslize direita→esquerda e voltando em esquerda→direita, travando em `0` e `N-1` | Should | Deslizar direita→esquerda na página `0` abre página `1`; deslizar direita→esquerda na última página não altera a página; toques curtos continuam entregues aos plugins. | 🟢 |

## 6. Requisitos Não Funcionais

| Tipo | Requisito | Evidência ou justificativa | Confidência |
|------|-----------|----------------------------|-------------|
| Desempenho | Transição de página em memória e disparo de eventos aos plugins conclui em menos de `50` milissegundos antes da renderização de imagens | Proporciona resposta imediata ao usuário durante uso ao vivo. | 🟢 |
| Confiabilidade | Troca de página iniciada pelo hardware físico funciona mesmo quando a janela de configuração está oculta em segundo plano (bandeja do sistema) | No uso cotidiano o aplicativo roda oculto na bandeja; navegação não pode depender de janela visível na tela. | 🟢 |
| Compatibilidade | Toques simples, toques longos e despertar de repouso do dispositivo na faixa sensível ao toque continuam funcionando sem regressão | Evita que um deslize em tela adormecida troque de página acidentalmente ou quebre plugins de mostradores. | 🟢 |

## 7. Critérios de Aceitação

```gherkin
Cenário: Ciclo de vida completo e wrap-around ao acionar Próxima Página na última página
  Dado um perfil ativo com 3 páginas (índices 0, 1 e 2) posicionado na página 2
  Quando o usuário pressiona a tecla da ação nativa "Próxima Página"
  Então os plugins da página 2 recebem o evento "willDisappear"
  E os plugins da página 0 recebem o evento "willAppear"
  E a página 0 torna-se a página ativa persistida do perfil

Cenário: Reindexação sem perda ao excluir página intermediária
  Dado um perfil com 3 páginas (0, 1 e 2) onde a página 2 possui imagem personalizada na tecla 0
  Quando o usuário exclui a página 1
  Então o perfil passa a ter 2 páginas (0 e 1)
  E a ação que estava na página 2 passa a ter página 1 em seu contexto e mantém sua imagem personalizada

Cenário: Deslize em carrossel natural na faixa sensível ao toque travando na última página
  Dado um dispositivo com faixa sensível ao toque exibindo um perfil de 2 páginas (0 e 1) na página 0
  Quando o usuário desliza o dedo da direita para a esquerda por 120 pixels
  Então o dispositivo alterna para a página 1
  E quando o usuário desliza novamente da direita para a esquerda por 120 pixels na página 1
  Então o dispositivo permanece na página 1 sem ciclar para a página 0

Cenário: Impedimento de exclusão da única página restante do perfil (caso negativo)
  Dado um perfil que possui apenas 1 página (índice 0)
  Quando uma operação solicita excluir a página de índice 0
  Então o sistema recusa a exclusão mantendo a página 0 intacta

Cenário: Destino inexistente na ação Ir para Página (caso negativo)
  Dado um perfil com 2 páginas (índices 0 e 1) e uma ação "Ir para Página" configurada para a página de índice 4
  Quando o usuário pressiona a tecla da ação "Ir para Página"
  Então o sistema mantém a página atual e emite sinal visual de alerta na tecla acionada
```

## 8. Prioridade MoSCoW

| Item | MoSCoW | Justificativa |
|------|--------|---------------|
| RF-01 | Must | Sem ciclo `willDisappear`/`willAppear`, plugins perdem sincronia com o visor físico. |
| RF-02 | Must | Operações essenciais para criar, organizar e remover páginas. |
| RF-03 | Must | Evita corrupção de contextos e perda de imagens ao apagar ou reordenar páginas. |
| RF-04 | Must | Permite navegar páginas em todos os modelos de dispositivos. |
| RF-05 | Should | Entrega experiência de carrossel natural nos modelos com faixa sensível ao toque. |
| RNF de Confiabilidade | Must | Uso real do dispositivo ocorre majoritariamente com janela oculta na bandeja. |

## 9. Esclarecimentos

### Sessão 2026-11-27

- **Q:** Nas ações *Próxima Página* / *Página Anterior* (e giro de mostrador), como agir nas extremidades? **R:** Ciclar nas extremidades (*wrap-around*: avançar na última volta à página `0`; voltar na `0` vai à última).
- **Q:** Na faixa sensível ao toque (*touchstrip*), qual direção e limite usar no gesto de deslize horizontal (*swipe*)? **R:** Carrossel natural (deslizar da direita para a esquerda avança página; esquerda para a direita volta) travando nos limites `0` e `N-1`.

## 10. Lacunas

Nenhuma lacuna pendente.

## 11. Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-27 | Versão inicial gerada por `/reversa-requirements` | reversa |
| 2026-11-27 | 2 dúvidas resolvidas e integradas via `/reversa-clarify` | reversa |
