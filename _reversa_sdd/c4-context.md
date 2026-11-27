# C4 Nível 1: Diagrama de Contexto — OpenDeck

```mermaid
flowchart LR
    User([Usuário Desktop]) -->|Configura ações / Pressiona hardware| OpenDeck[OpenDeck Desktop App]
    OpenDeck <-->|USB HID| Hardware[Dispositivos Elgato Stream Deck]
    OpenDeck <-->|WebSocket + HTTP 127.0.0.1| Plugins[Plugins Externos SDK / OpenAction]
    OpenDeck -->|HTTPS| GitHub[GitHub Releases / Catálogo de Plugins]
    OS[Sistema Operacional / Window Manager] -->|Janela ativa / Lock / Power| OpenDeck
```
