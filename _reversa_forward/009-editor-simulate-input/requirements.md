# Requisitos do editor visual de Simulate Input

## 1. Resumo executivo

Configurar sequências de teclado e mouse em Blocos ou no editor Código dentro do Property Inspector existente.

## 2. Contexto a partir do legado

- 🟢 `_reversa_sdd/architecture.md#1-visão-geral-arquitetural` registra os Property Inspectors em iframe e o protocolo de plugins.
- 🟢 `_reversa_sdd/domain.md#2-regras-de-negócio-confirmadas-e-inferidas` descreve a propriedade de instâncias por contexto.
- 🟢 `_reversa_sdd/code-analysis.md#8-módulo-starterpack_plugin` identifica o Starter Pack. O plugin Simulate Input interpreta `Vec<Token>` usando RON e Enigo.

## 3. Personas e cenários de uso

Quem atribui uma ação ao Stream Deck monta atalhos e outras sequências no painel. Quem já usa RON pode editar sequências diretamente.

## 4. Regras de negócio novas ou alteradas

Blocos e Código são duas representações da sequência de um gatilho. Validar e converter nunca executa entradas.

## 5. Requisitos funcionais

| ID | Requisito | Prioridade | Aceite | Confidência |
|---|---|---|---|---|
| RF-01 | Abrir Blocos por padrão, com cartões editáveis | Must | Adicionar, duplicar, remover e reordenar com teclado | 🟢 |
| RF-02 | Cobrir os nove tokens de Enigo e atalhos compostos | Must | Converter todos os tokens, variantes e valores aceitos na plataforma | 🟢 |
| RF-03 | Separar as sequências de cada gatilho | Must | Botão tem pressionar/soltar; encoder oferece também os dois sentidos | 🟢 |
| RF-04 | Preservar Código e perfis existentes | Must | Aceitar sintaxe existente, manter rascunho inválido e última sequência válida | 🟢 |

## 6. Requisitos não funcionais

- 🟢 Usar parser e serializador do próprio plugin.
- 🟢 Manter navegação por teclado, estado vazio e layout compacto.

## 7. Critérios de aceitação

Código existente abre em Blocos sem regravar. Blocos revisados voltam a Código sem alterar a ordem. Erro de sintaxe impede aplicar e preserva o rascunho enquanto o painel está aberto.

## 8. Prioridade MoSCoW

Todos os requisitos estão no escopo da entrega. Execução continua pelos gatilhos físicos existentes.

## 9. Esclarecimentos

Aplicação explícita por gatilho. Texto inválido permanece em memória durante a inspeção. A lista de teclas reflete a plataforma atual.

## 10. Lacunas

Validar execução física em cada plataforma fica fora da validação local do editor.

## 11. Histórico de alterações

Versão inicial em 2026-12-03.
