# Design: Gestão de Perfis e Persistência (`gestao-de-perfis`)

* **Estruturas:** `Profile`, `DeviceConfig`, `DiskProfile`, `DiskActionContext`, `ApplicationProfiles` (`src-tauri/src/shared.rs`, `store/profiles.rs`, `store/simplified_profile.rs`). 🟢
* **Concorrência:** `DEVICE_STORES` e `PROFILE_STORES` protegidos por `RwLock` via `acquire_locks()` / `acquire_locks_mut()`. 🟢
* **Flush periódico:** `main.rs` executa `flush_stale_profiles()` a cada `30s` e no `RunEvent::Exit`. 🟢
