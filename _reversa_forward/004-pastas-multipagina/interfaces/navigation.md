# Contratos de navegação

O evento page_changed inclui o ID opcional da pasta além de dispositivo, perfil e índice visual da página. Ações da pasta usam token f<pasta>-<página> no segmento de página do contexto WebSocket e do contexto em disco. IDs da raiz preservam o formato atual. Operações de pasta falham com erro Tauri quando alvo, contexto ou capacidade são inválidos.
