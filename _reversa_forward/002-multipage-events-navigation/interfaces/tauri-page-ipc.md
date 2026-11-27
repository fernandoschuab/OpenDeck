# Interface: Comandos IPC Tauri e Eventos de Paginação

> Identificador: `002-multipage-events-navigation`
> Tipo: Tauri Commands (`invoke`) + Tauri Window Events (`emit`/`listen`) + WebSocket Inbound

## 1. Comandos Tauri (`invoke`)

| Comando | Parâmetros | Retorno | Erros esperados |
|---------|------------|---------|-----------------|
| `get_selected_page` | `{ device: string }` | `number` (`0..9`) | Dispositivo não encontrado. |
| `set_selected_page` | `{ device: string, page: number }` | `number` (`0..9`) | Dispositivo não encontrado; `page >= pages.len()`. |
| `create_page` | `{ device: string, name?: string \| null }` | `Profile` | Dispositivo não encontrado; limite `MAX_PAGES` (`10`) atingido. |
| `delete_page` | `{ device: string, page: number }` | `Profile` | Dispositivo não encontrado; perfil possui apenas `1` página; `page >= pages.len()`. |
| `rename_page` | `{ device: string, page: number, name?: string \| null }` | `Profile` | Dispositivo não encontrado; `page >= pages.len()`. |
| `reorder_pages` | `{ device: string, fromPage: number, toPage: number }` | `Profile` | Dispositivo não encontrado; índices fora de `0..pages.len()`. |

- **Idempotência de `set_selected_page`:** Se `page == current_page`, não emite `willDisappear` duplicado nem apaga tela física, retornando `current_page` imediatamente.

## 2. Eventos Emitidos pelo Backend (`window.emit`)

- **`"page_changed"`**: payload `{ device: string, profile: string, page: number }` — emitido após qualquer mudança efetiva de página (por comando UI, tecla física, mostrador, `create_page` ou `delete_page`) para sincronizar estado da UI e acionar renderização dos `<canvas>`.

## 3. Evento Inbound WebSocket (`touchscreenSwipe`)

```json
{
  "event": "touchscreenSwipe",
  "payload": {
    "device": "sd-XXXXXX",
    "start": [620, 50],
    "end": [180, 54]
  }
}
```
- Autenticado pelo namespace do dispositivo (`DEVICE_NAMESPACES`), idêntico a `touchscreenPress`.
