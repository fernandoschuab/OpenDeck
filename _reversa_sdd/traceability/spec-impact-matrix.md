# Spec Impact Matrix — OpenDeck

> Gerado por: `reversa-architect`
> Data: `2026-11-27`

| Módulo / Componente | Impacta | É Impactado Por |
|---------------------|---------|-----------------|
| `shared_core` | `store`, `events_frontend`, `events_protocol`, `plugins`, `hardware_watchers`, `frontend_ui` | — (núcleo de tipos) |
| `store` | `events_frontend`, `events_protocol`, `hardware_watchers` | `shared_core` |
| `events_frontend` | `frontend_ui`, `events_protocol`, `hardware_watchers` | `shared_core`, `store` |
| `events_protocol` | `starterpack_plugin`, plugins externos, `hardware_watchers` | `shared_core`, `store`, `events_frontend` |
| `plugins` | `shared_core` (`CATEGORIES`), `events_protocol` | `store` (`Settings`) |
| `hardware_watchers` | `events_protocol`, `frontend_ui` (via emit) | `shared_core`, `store`, `events_frontend` |
| `frontend_ui` | `events_frontend` (via `invoke`) | `shared_core` (tipos espelhados), `events_frontend` (eventos) |
