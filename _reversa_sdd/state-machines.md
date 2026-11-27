# Máquinas de Estado — OpenDeck

> Gerado por: `reversa-detective`
> Data: `2026-11-27`

## 1. Ciclo de Vida de Perfil e Visibilidade de Instâncias

```mermaid
stateDiagram-v2
    [*] --> Desconectado
    Desconectado --> PerfilAtivo : register_device -> willAppear
    PerfilAtivo --> PerfilSujo : setTitle / setImage / setState / keyUp
    PerfilSujo --> PerfilAtivo : flush_stale_profiles (30s) ou save_profile_now
    PerfilAtivo --> TrocandoPerfil : set_selected_profile -> willDisappear + clear_screen
    TrocandoPerfil --> PerfilAtivo : carrega novo perfil -> willAppear + save
    PerfilAtivo --> Desconectado : deregister_device -> willDisappear + flush
```

## 2. Estado de Repouso do Dispositivo (`device_sleep.rs`)

```mermaid
stateDiagram-v2
    [*] --> Acordado : apply_initial_device_sleep
    Acordado --> Dormindo : inatividade >= sleep_timeout_minutes ou lock de tela
    Dormindo --> Acordado : note_activity (descarta 1º toque) ou wake_device
```
