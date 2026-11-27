# Tasks: Gestão de Perfis e Persistência (`gestao-de-perfis`)

| ID | Tarefa | Origem no Legado | Pronto quando | Confidência |
|----|--------|------------------|---------------|-------------|
| T-GP-01 | Implementar `Store<T>` atômico com `.temp`/`.bak` | `src-tauri/src/store/mod.rs` | `new` e `save` preservam symlinks e recuperam `.temp`/`.bak` | 🟢 |
| T-GP-02 | Implementar `DiskProfile` e `ProfileStores` | `src-tauri/src/store/simplified_profile.rs`, `profiles.rs` | Perfis carregam, salvam e filtram plugins ausentes | 🟢 |
| T-GP-03 | Implementar `application_watcher` | `src-tauri/src/application_watcher.rs` | Emite `switch_profile` ao detectar troca de janela | 🟢 |
