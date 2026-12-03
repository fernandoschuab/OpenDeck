# Mensagens do editor

O Property Inspector envia `inputSimulationEditor` em `sendToPlugin`, com id de correlação e operação `keys`, `parse` ou `format`. A resposta `sendToPropertyInspector` devolve o id com resultado ou erro. O payload de tokens é a representação Serde de Enigo. Operações são idempotentes e têm timeout no painel. Persistência usa `setSettings` com o contexto atual.
