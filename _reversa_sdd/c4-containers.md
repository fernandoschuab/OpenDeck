# C4 Nível 2: Diagrama de Containers — OpenDeck

```mermaid
flowchart TB
    subgraph OpenDeck["OpenDeck (Tauri v2)"]
        Backend["Core Backend (Rust / Tokio)"]
        Frontend["UI WebView (SvelteKit + Tailwind + Canvas)"]
        Webserver["HTTP Asset Server (tiny_http :57118)"]
        Storage[("Config & Profiles JSON (~/.config/opendeck)")]
    end
    PluginProc["Processos de Plugins (Native / Node.js / Wine / Webview)"]
    HW["Hardware USB HID"]

    Frontend <-->|Tauri IPC invoke/emit| Backend
    Backend <-->|Leitura/Escrita Atômica| Storage
    Backend <-->|WebSocket :57116| PluginProc
    Frontend -->|iframe src| Webserver
    Webserver -->|Lê assets/PIs| Storage
    Backend <-->|elgato-streamdeck| HW
```
