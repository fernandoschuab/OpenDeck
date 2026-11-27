# Requirements: Execução de Ações e Plugins (`execucao-de-acoes-e-plugins`)

> Gerado por: `reversa-writer` | Data: `2026-11-27` | Confidência: 🟢 CONFIRMADO

## 1. Resumo
Fornece comunicação WebSocket compatível com Elgato Stream Deck SDK / OpenAction, ações nativas compostas (`opendeck.multiaction`, `opendeck.toggleaction`), servidor HTTP para Property Inspectors e gerenciamento de processos de plugins. 🟢

## 2. Requisitos Funcionais

| ID | Requisito | MoSCoW | Confidência |
|----|-----------|--------|-------------|
| RF-AP-01 | Validar `instance.action.plugin == uuid` em eventos inbound e namespace em eventos de dispositivo | Must | 🟢 |
| RF-AP-02 | Enfileirar mensagens em `PLUGIN_QUEUES` até o registro WebSocket do plugin | Must | 🟢 |
| RF-AP-03 | Executar `Multi Action` sequencialmente com delays e `Toggle Action` ciclando estados | Must | 🟢 |
| RF-AP-04 | Servir assets e PIs em `127.0.0.1:(PORT_BASE + 2)` com proxy de `window.open` e `fetch` | Must | 🟢 |

## 3. Critérios de Aceitação

```gherkin
Cenário: Rejeição de alteração de instância por plugin não proprietário
  Dado uma instância cujo plugin proprietário é "com.exemplo.a"
  Quando o plugin "com.exemplo.b" envia setTitle para esse context
  Então o backend descarta o evento sem alterar o perfil nem notificar a UI
```
