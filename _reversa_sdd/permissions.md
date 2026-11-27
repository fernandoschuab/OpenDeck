# Matriz de Permissões — OpenDeck

> Gerado por: `reversa-detective`
> Data: `2026-11-27`

| Ator | Escopo de Acesso | Mecanismo de Validação | Fonte |
|------|------------------|------------------------|-------|
| **Frontend WebView (`main`)** | Total via IPC Tauri (`invoke`) | Capabilities Tauri (`src-tauri/capabilities/main.json`) | `main.rs` |
| **Plugin Padrão (`registered_plugin`)** | Apenas instâncias com `action.plugin == uuid` e `global_settings` do próprio `uuid` | Checagem em `events/inbound/mod.rs:88-113` | `inbound/mod.rs` |
| **Plugin de Dispositivo (`DEVICE_NAMESPACES`)** | Eventos de hardware (`RegisterDevice`, `KeyDown/Up`, etc.) do prefixo de 2 chars | `DEVICE_NAMESPACES.get(&device_id[..2]) == uuid` (commit `e38c902`) | `inbound/mod.rs` |
| **Starterpack / Alt Elgato** | `SwitchProfile` e `DeviceBrightness` | Whitelist explícita de UUID (`com.amansprojects.starterpack.sdPlugin`, `opendeck_alternative_elgato_implementation`) | `inbound/mod.rs:114-119` |
| **CLI `--process-message`** | Bypass (`skip_auth = true`, `uuid = ""`) | Apenas instância local single-instance | `main.rs:360` |
| **Webserver HTTP (`PORT_BASE + 2`)** | Leitura dentro de `config_dir` (ou irrestrito se `settings.developer == true`) | `path.canonicalize().starts_with(&prefix)` | `plugins/webserver.rs:49-53` |
