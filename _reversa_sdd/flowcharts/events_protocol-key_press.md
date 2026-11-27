# Fluxograma: `events_protocol` — Pressionamento de Tecla (`key_down` / `key_up`)

```mermaid
flowchart TD
    A[Hardware ButtonDown] --> B[elgato.rs -> inbound::key_down]
    B --> C{device_sleep::note_activity acordou?}
    C -- Sim --> Z[Descarta evento]
    C -- Não --> D[outbound::keypad::key_down]
    D --> E[Salva KEY_DOWN_TARGETS dev,key = Context]
    E --> F{Tipo de ActionInstance?}
    F -- multiaction --> G[Libera locks -> Loop children 100ms + delays -> Atualiza states]
    F -- toggleaction --> H[Envia keyDown ao child em current_state]
    F -- normal --> I[Envia keyDown ao plugin via WebSocket]
```
