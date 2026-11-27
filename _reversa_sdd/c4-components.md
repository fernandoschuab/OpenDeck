# C4 Nível 3: Diagrama de Componentes — Backend & Frontend

```mermaid
flowchart LR
    subgraph Backend["src-tauri/src"]
        Shared["shared.rs (Modelos & DEVICES/CATEGORIES)"]
        Store["store/ (Store<T>, profiles.rs, simplified_profile.rs)"]
        FrontendEv["events/frontend/ (Comandos Tauri)"]
        Protocol["events/{inbound,outbound}/ (WebSocket Router)"]
        PluginsMod["plugins/ (Lifecycle, Manifest, Webserver)"]
        Watchers["elgato.rs + application_watcher.rs + device_sleep.rs"]
    end
    subgraph Frontend["src/"]
        Views["routes/+page.svelte, DeviceView, ProfileManager"]
        KeyRender["Key.svelte + rendererHelper.ts"]
        PIView["PropertyInspectorView.svelte"]
    end

    Views -->|invoke| FrontendEv
    KeyRender -->|update_image| FrontendEv
    FrontendEv --> Store
    FrontendEv --> Protocol
    Watchers --> Protocol
    Watchers --> Store
    Protocol --> Store
    PluginsMod --> Shared
    PIView -->|WebSocket + postMessage| PluginsMod
```
