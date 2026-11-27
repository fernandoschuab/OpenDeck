# Requirements: Modelo de Dados e Persistência Multipágina

> Identificador: `001-multipage-core-store`
> Data: `2026-11-27`
> Pasta da extração reversa: `_reversa_sdd/`
> Confidência: 🟢 CONFIRMADO, 🟡 INFERIDO, 🔴 LACUNA / DÚVIDA

## 1. Resumo executivo

Esta entrega introduz suporte a múltiplas páginas independentes (de `1` a `10` páginas) dentro de cada perfil de dispositivo no aplicativo controlador de teclas e mostradores programáveis. Usuários com dezenas de atalhos deixam de criar múltiplos perfis separados em pastas apenas para expandir o espaço físico do equipamento. A solução preserva leitura integral de arquivos de perfil existentes, persiste a última página ativa por perfil em disco e isola contextos e imagens de cada página sem colisão.

## 2. Contexto a partir do legado

| Fonte | Trecho relevante | Confidência |
|-------|------------------|-------------|
| `n/a (modo greenfield: _reversa_sdd/ vazio)` | Execução iniciada sem extração reversa prévia; decisões de domínio confirmadas diretamente com o usuário. | 🟢 |

## 3. Personas e cenários de uso

| Persona | Objetivo | Cenário-chave |
|---------|----------|---------------|
| Usuário avançado de produtividade | Organizar até 10 páginas de ações dentro do mesmo perfil associado a um aplicativo | Alterna entre páginas de edição, áudio e exportação mantendo o mesmo perfil ativo e retomando na última página usada. |
| Usuário existente em atualização | Preservar perfis configurados em versões anteriores sem perda de ícones ou ações | Abre o aplicativo atualizado e encontra todos os perfis e imagens personalizadas carregados na página `0`. |
| Desenvolvedor de plugin externo | Atualizar títulos e imagens em segundo plano sem sobrescrever botões de outra página | Envia atualização de estado para uma instância em página inativa e o estado fica salvo apenas naquela página. |

## 4. Regras de negócio novas ou alteradas

1. **RN-01:** Todo perfil de dispositivo possui entre `1` e `10` páginas (índices `0` a `9`); todos os controles físicos do dispositivo — grade de teclas (`keys`), pontos de toque (`touchpoints`), mostradores rotativos (`sliders`) e barra informativa (`infobars`) — paginam juntos como coleções independentes por página. 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: nova
2. **RN-02:** O identificador de localização (*Contexto*) e o identificador de instância (*Contexto de Ação*) incluem obrigatoriamente o índice numérico da página (`0` a `9`), garantindo unicidade entre botões na mesma posição física em páginas distintas. 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: alterada
3. **RN-03:** A gravação em disco no formato JSON (*JavaScript Object Notation*) mantém os dados da primeira página (índice `0`) na estrutura raiz legada e armazena páginas adicionais (`1` a `9`) em coleção complementar opcional, omitida quando o perfil possui apenas `1` página. 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: alterada
4. **RN-04:** O sistema persiste em disco o índice da última página ativa por perfil em cada dispositivo conectado, restaurando-a ao reabrir o aplicativo ou reativar o perfil; caso o índice salvo exceda o total de páginas do perfil carregado, o sistema seleciona automaticamente o índice `0`. 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: nova
5. **RN-05:** Arquivos de imagens customizadas de cada instância de ação residem em diretórios isolados que incorporam o índice da página (`0` a `9`), mantendo leitura retrocompatível de diretórios antigos sem prefixo de página para a página `0`. 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: alterada
6. **RN-06:** Atualizações visuais enviadas para a tela física do dispositivo são descartadas sempre que o perfil ou o índice de página do contexto de origem divergir do perfil e da página atualmente ativos no dispositivo. 🟢
   - Origem no legado: `n/a (modo greenfield)`
   - Tipo: alterada

## 5. Requisitos Funcionais

| ID | Requisito | Prioridade | Critério de aceite | Confidência |
|----|-----------|------------|--------------------|-------------|
| RF-01 | Representar de `1` a `10` páginas ordenadas dentro de um perfil, dimensionando independentemente teclas, pontos de toque, mostradores e barras informativas em cada página | Must | Perfil carregado expõe lista ordenada de `1` a `10` páginas com vetores de todos os controles dimensionados segundo o dispositivo; tentativa de exceder `10` páginas é recusada. | 🟢 |
| RF-02 | Carregar perfis legados sem campo de páginas adicionais convertendo-os em memória para `1` página (índice `0`) sem perda de ações, estados, configurações ou ícones personalizados | Must | Arquivo JSON legado abre com todas as instâncias e imagens preservadas na página `0` e, se não houver segunda página criada, salva mantendo compatibilidade raiz. | 🟢 |
| RF-03 | Incorporar o índice da página na formatação textual e leitura do Contexto e do Contexto de Ação, preservando leitura de strings legadas sem página como página `0` | Must | Duas ações na posição física `0` das páginas `0` e `1` geram strings de contexto distintas; strings legadas de `3` ou `5` segmentos são interpretadas como página `0`. | 🟢 |
| RF-04 | Persistir e consultar em disco o índice da página ativa de cada perfil por dispositivo, aplicando fallback automático para índice `0` quando fora dos limites | Must | Reiniciar o aplicativo ou alternar entre dois perfis restaura a última página ativa de cada perfil; se a página salva não existir mais, retorna `0`. | 🟢 |
| RF-05 | Isolar diretórios de imagens customizadas por página em criação, leitura, movimentação, renomeação e remoção de instâncias ou perfis | Must | Definir imagem customizada na posição `0` da página `1` não altera nem remove o arquivo de imagem da posição `0` na página `0`. | 🟢 |
| RF-06 | Bloquear envio de imagem ao hardware quando o contexto da imagem pertencer a página diferente da página ativa no instante da escrita | Must | Atualização assíncrona originada na página `0` recebida `10` milissegundos após mudança para a página `1` não altera o visor físico da página `1`. | 🟢 |

## 6. Requisitos Não Funcionais

| Tipo | Requisito | Evidência ou justificativa | Confidência |
|------|-----------|----------------------------|-------------|
| Confiabilidade | Escrita de perfis e configurações de página ativa em disco utiliza arquivo temporário e substituição atômica, preservando a página `0` legível por versões anteriores do aplicativo | Evita corrupção de perfil em queda de energia e impede perda total em regressão de versão do aplicativo. | 🟢 |
| Desempenho | Busca e mutação de um espaço de ação por contexto (`dispositivo`, `perfil`, `página`, `controlador`, `posição`) executa em tempo constante `O(1)` por índice de vetor | Mantém resposta imediata ao pressionar teclas físicas ou girar mostradores em perfis de até `10` páginas. | 🟢 |
| Segurança | Validação de propriedade de instância compara o UUID (*Universally Unique Identifier*) do plugin contra a instância localizada pelo contexto completo com página | Impede que um plugin modifique ações pertencentes a outro plugin em páginas ativas ou inativas. | 🟢 |
| Observabilidade | Falhas ao ler contextos legados ou limites inválidos de página geram registro de aviso nos logs de diagnóstico sem encerrar o processo principal | Facilita depuração de perfis editados manualmente sem travar o controlador. | 🟡 |

## 7. Critérios de Aceitação

```gherkin
Cenário: Carregamento transparente de perfil legado de página única
  Dado um arquivo de perfil existente gravado no formato antigo sem coleção de páginas adicionais
  Quando o sistema carrega o perfil para um dispositivo de 15 teclas, 2 pontos de toque e 1 barra informativa
  Então o perfil em memória contém exatamente 1 página no índice 0 com todos os controles preservados
  E ao salvar o perfil sem adicionar novas páginas a estrutura raiz permanece compatível com versões anteriores

Cenário: Isolamento de contexto, controles e imagem entre duas páginas na mesma posição física
  Dado um perfil com 2 páginas onde a tecla 0 e a barra informativa 0 possuem ações distintas nas páginas 0 e 1
  Quando o usuário define uma imagem personalizada na tecla 0 da página 1
  Então o arquivo de imagem é gravado em subdiretório exclusivo da página 1
  E os controles e imagens da página 0 permanecem inalterados

Cenário: Restauração da última página ativa persistida por perfil
  Dado que o usuário selecionou a página 2 no perfil "Edicao" e fechou o aplicativo controlador
  Quando o aplicativo controlador é iniciado novamente ou o perfil "Edicao" volta a ser selecionado
  Então o sistema restaura automaticamente a página 2 como página ativa daquele perfil

Cenário: Leitura retrocompatível de identificador textual de contexto legado
  Dado um identificador de ação em disco gravado no formato antigo de 3 segmentos "Keypad.4.0"
  Quando o sistema reconstrói a instância de ação em memória
  Então a instância recebe página 0, controlador "Keypad", posição 4 e índice 0

Cenário: Recusa ao ultrapassar o limite máximo de 10 páginas por perfil (caso negativo)
  Dado um perfil que já possui 10 páginas configuradas (índices 0 a 9)
  Quando uma operação solicita adicionar uma décima primeira página ao perfil
  Então o sistema recusa a operação com erro de limite máximo atingido e mantém as 10 páginas intactas

Cenário: Descarte de atualização visual atrasada de página inativa (caso negativo)
  Dado que o dispositivo exibe a página 1 do perfil atual
  Quando o sistema recebe um pedido de desenho de imagem no hardware referenciando a página 0 do mesmo perfil
  Então o sistema ignora o envio ao dispositivo físico e mantém os visores da página 1 intactos
```

## 8. Prioridade MoSCoW

| Item | MoSCoW | Justificativa |
|------|--------|---------------|
| RF-01 | Must | Base estrutural indispensável para existência de até `10` páginas independentes no perfil. |
| RF-02 | Must | Impede perda de dados e ícones personalizados de perfis já criados por usuários atuais. |
| RF-03 | Must | Sem página no contexto, plugins e estados colidem na mesma tecla física. |
| RF-04 | Must | Garante continuidade de uso persistindo a última página ativa de cada perfil. |
| RF-05 | Must | Impede sobrescrita silenciosa de ícones personalizados em disco. |
| RF-06 | Must | Elimina ícones fantasmas no hardware durante navegação rápida entre páginas. |
| RNF de Confiabilidade | Must | Protege integridade dos arquivos de perfil em falhas e em downgrade de versão. |
| RNF de Desempenho | Should | Garante latência imperceptível no acionamento físico de botões. |

## 9. Esclarecimentos

### Sessão 2026-11-27

- **Q:** Como tratar a retenção do índice da página ativa de cada perfil? **R:** Persistir última página ativa por perfil em disco (restaura onde parou ao reabrir ou trocar perfil).
- **Q:** Em modelos com barra informativa (`Infobar`) e pontos de toque (`Touchpoints`), qual o escopo na paginação? **R:** Todos os controles paginam juntos (`keys`, `sliders`, `touchpoints` e `infobars` independentes por página).
- **Q:** Qual limite máximo de páginas permitir dentro de um mesmo perfil? **R:** Limite máximo de `10` páginas por perfil (índices `0` a `9`).

## 10. Lacunas

Nenhuma lacuna pendente.

## 11. Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-27 | Versão inicial gerada por `/reversa-requirements` | reversa |
| 2026-11-27 | 3 dúvidas resolvidas e integradas via `/reversa-clarify` | reversa |
