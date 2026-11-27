# Requirements: Interface Visual e Sincronização Multipágina

> Identificador: `003-multipage-frontend-ui`
> Data: `2026-11-27`
> Pasta da extração reversa: `_reversa_sdd/`
> Confidência: 🟢 CONFIRMADO, 🟡 INFERIDO, 🔴 LACUNA / DÚVIDA

## 1. Resumo executivo

Esta entrega constrói a experiência visual de múltiplas páginas na janela de configuração do aplicativo controlador, conectando a interface aos modelos e comandos entregues nas features `001-multipage-core-store` e `002-multipage-events-navigation`. O usuário passa a visualizar, criar, renomear opcionalmente, selecionar, reordenar e excluir páginas por uma barra de paginação integrada abaixo da grade do dispositivo, configurar a página de destino na ação nativa *Ir para Página* e utilizar inspetores de propriedade sem degradação de memória.

## 2. Contexto a partir do legado

| Fonte | Trecho relevante | Confidência |
|-------|------------------|-------------|
| `n/a (modo greenfield: _reversa_sdd/ vazio)` | Consome os contratos de `Profile.pages`, `Context.page`, comandos de paginação e evento `page_changed` definidos nas features `001` e `002`. | 🟢 |

## 3. Personas e cenários de uso

| Persona | Objetivo | Cenário-chave |
|---------|----------|---------------|
| Usuário configurador no desktop | Navegar, criar, nomear, organizar e excluir páginas visualmente enquanto monta seus atalhos | Clica no botão `+` abaixo da grade para criar a página `2`, dá duplo clique para nomeá-la `Áudio` (`2 · Áudio`) e alterna abas com um clique. |
| Usuário movendo atalhos entre páginas | Copiar ou mover botões configurados de uma página para outra sem refazer configurações | Copia ou arrasta uma ação da página `1` sobre a aba `2` e solta numa tecla livre preservando título, ícone e parâmetros. |
| Usuário com perfil extenso (até 10 páginas) | Manter a janela de configuração rápida e leve em memória | Alterna páginas num dispositivo de 32 teclas com 10 páginas sem carregar centenas de quadros de inspeção ocultos ao mesmo tempo. |

## 4. Regras de negócio novas ou alteradas

1. **RN-01:** Os modelos de dados da camada visual espelham estritamente o modelo multipágina do núcleo (`Profile` contendo lista de `Page`, `Context` contendo `page` e parsing de contexto de `6` segmentos), mantendo compatibilidade total em grade principal, sub-ações compostas e menus de contexto. 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: alterada
2. **RN-02:** Uma barra de paginação posicionada abaixo da visualização física do dispositivo exibe números compactos por padrão (`1`, `2`, `3`) e suporta nome opcional por página editável por duplo clique ou menu contextual (`2 · Áudio`), destacando a página ativa, permitindo adicionar página (desabilitando `+` ao atingir `10` páginas), reordenar páginas e remover páginas (indisponível quando houver apenas `1` página). 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: nova
3. **RN-03:** Ao trocar de página (pela barra visual, atalho ou evento físico vindo do dispositivo), a seleção de ação inspecionada e eventuais menus flutuantes abertos são limpos imediatamente, evitando edição acidental de ações da página anterior. 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: alterada
4. **RN-04:** O painel de inspeção de propriedades mantém quadros ativos em memória apenas para as instâncias pertencentes à página atualmente selecionada (e suas sub-ações), evitando multiplicação de consumo de memória pelo total de páginas do perfil. 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: alterada
5. **RN-05:** A ação nativa *Ir para Página* apresenta seletor visual simples no painel de propriedades permitindo escolher o número da página de destino (`1` a `10`), salvando a escolha nas configurações da instância. 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: nova
6. **RN-06:** O usuário pode copiar e colar ações entre páginas diferentes, bem como arrastar uma ação sobre a aba de outra página na barra de paginação por `350` milissegundos para alternar para aquela página durante o arraste e soltá-la numa posição livre; ao excluir uma página, o sistema solicita diálogo de confirmação apenas quando a página possuir ao menos `1` ação configurada, excluindo páginas totalmente vazias de imediato. 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: nova

## 5. Requisitos Funcionais

| ID | Requisito | Prioridade | Critério de aceite | Confidência |
|----|-----------|------------|--------------------|-------------|
| RF-01 | Sincronizar tipos da interface visual (`Profile`, `Page`, `Context`) e todos os pontos de leitura de string de contexto para o formato de `6` segmentos com página | Must | Checagem estática de tipos aprova sem erros; cliques, edição de estado, alertas visuais (`OK`/alerta) e ações compostas funcionam em qualquer página `0..9`. | 🟢 |
| RF-02 | Exibir barra de paginação abaixo da grade do dispositivo com abas compactas (`1` ou `1 · Nome`), edição de nome opcional por duplo clique/menu, adição (`+` até `10`), reordenação, exclusão condicional (confirma só se houver ação) e sincronização via evento `page_changed` | Must | Clicar em aba muda grade e hardware; página vazia exclui sem modal; página com ação exibe confirmação; evento físico atualiza aba ativa. | 🟢 |
| RF-03 | Limitar a montagem de quadros de inspeção de propriedades às instâncias da página ativa e limpar a seleção inspecionada a cada troca de página | Must | Em perfil com `5` páginas de `15` ações, o documento visual contém no máximo os quadros de inspeção das `15` ações da página visível. | 🟢 |
| RF-04 | Exibir formulário nativo de configuração da página alvo (`1` a `10`) no painel de propriedades quando uma instância de *Ir para Página* estiver selecionada | Must | Selecionar *Ir para Página* exibe seletor de página destino; alterar o valor persiste imediatamente na instância. | 🟢 |
| RF-05 | Permitir copiar/colar instâncias entre páginas distintas e alternar automaticamente para outra página ao manter uma ação arrastada sobre a aba dessa página por `350` milissegundos | Should | Arrastar tecla da página `1`, pausar `350` ms sobre aba `2` e soltar em slot vazio da página `2` move a ação com imagem e configurações intactas. | 🟢 |
| RF-06 | Adicionar chaves de tradução de paginação e da ação *Ir para Página* no arquivo base inglês (`en.json`) e em português (`pt_BR.json`, ou equivalente instalado) sem quebrar o carregador estrito de traduções | Must | Nenhum erro de chave ausente é disparado pela função de tradução em qualquer idioma configurado. | 🟢 |

## 6. Requisitos Não Funcionais

| Tipo | Requisito | Evidência ou justificativa | Confidência |
|------|-----------|----------------------------|-------------|
| Desempenho | Consumo de quadros embutidos (`iframes`) e conexões locais do painel de propriedades permanece `O(ações_por_página)` e nunca `O(total_de_páginas × ações)` | Evita degradação de memória e travamento da interface em perfis com até `10` páginas em dispositivos grandes (`32` teclas). | 🟢 |
| Acessibilidade | Controles da barra de paginação possuem navegação por teclado, papéis semânticos (`tablist`/`tab`) e rótulos descritivos para leitores de tela | Mantém conformidade com o padrão de acessibilidade já adotado na grade de teclas do aplicativo. | 🟢 |
| Usabilidade | Ajuste automático do tamanho mínimo da janela principal contabiliza a altura da barra de paginação sem cortar mostradores ou barra de propriedades | Impede rolagem vertical desnecessária em telas convencionais. | 🟡 |

## 7. Critérios de Aceitação

```gherkin
Cenário: Criação, renomeação opcional e exclusão imediata de página vazia
  Dado que o usuário visualiza um perfil de 1 página na janela principal
  Quando o usuário clica no botão "+" da barra de paginação
  Então a barra passa a exibir a aba "2" ativa com grade vazia
  E quando o usuário dá duplo clique na aba "2" e digita "Áudio"
  Então a aba passa a exibir "2 · Áudio"
  E quando o usuário aciona excluir na página "2 · Áudio" ainda vazia
  Então a página é removida imediatamente sem exibir diálogo de confirmação

Cenário: Pedido de confirmação ao excluir página contendo ações configuradas
  Dado uma página 2 contendo ao menos 1 ação configurada em suas teclas ou mostradores
  Quando o usuário aciona excluir na página 2
  Então o sistema exibe um diálogo de confirmação antes de efetivar a exclusão

Cenário: Isolamento de quadros do painel de propriedades por página ativa
  Dado um perfil com 3 páginas contendo 10 ações com inspetor de propriedade em cada página
  Quando o usuário seleciona a página 2
  Então apenas os 10 inspetores de propriedade da página 2 ficam montados no painel inferior
  E a seleção inspecionada anterior da página 1 é limpa

Cenário: Mover ação entre páginas por arraste sobre aba
  Dado uma ação configurada na tecla A1 da página 1 e a tecla A1 vazia na página 2
  Quando o usuário arrasta a tecla A1 da página 1 sobre a aba da página 2 por 350 milissegundos e solta na tecla A1
  Então a ação é movida para a tecla A1 da página 2 e removida da página 1

Cenário: Bloqueio visual ao atingir o limite máximo de 10 páginas (caso negativo)
  Dado um perfil que já possui 10 páginas criadas
  Quando o usuário observa a barra de paginação
  Então o botão "+" encontra-se desabilitado impedindo a criação da 11ª página
```

## 8. Prioridade MoSCoW

| Item | MoSCoW | Justificativa |
|------|--------|---------------|
| RF-01 | Must | Sem sincronia estrita de tipos e parse de `6` segmentos, toda a interface quebra. |
| RF-02 | Must | Principal ponto de controle visual das páginas pelo usuário. |
| RF-03 | Must | Evita vazamento severo de memória e conexões de inspetores em perfis grandes. |
| RF-04 | Must | Necessário para configurar o destino da ação nativa *Ir para Página*. |
| RF-05 | Should | Torna reorganização de botões entre páginas rápida e intuitiva. |
| RF-06 | Must | O carregador `i18n` lança exceção fatal caso falte chave no dicionário `en.json`. |

## 9. Esclarecimentos

### Sessão 2026-11-27

- **Q:** Como exibir os rótulos das abas na barra de paginação abaixo do dispositivo? **R:** Número compacto por padrão (`1 | 2 | 3 | +`), permitindo nome opcional por duplo clique ou menu contextual (ex.: `2 · Áudio`).
- **Q:** Quando solicitar confirmação antes de excluir uma página? **R:** Confirmar apenas quando a página contiver pelo menos `1` ação configurada (páginas vazias excluem direto).

## 10. Lacunas

Nenhuma lacuna pendente.

## 11. Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-27 | Versão inicial gerada por `/reversa-requirements` | reversa |
| 2026-11-27 | 2 dúvidas resolvidas e integradas via `/reversa-clarify` | reversa |
