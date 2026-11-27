# Dependências — OpenDeck

> Gerado por: `reversa-scout`
> Data: `2026-11-27`

## 1. Backend Rust (`src-tauri/Cargo.toml`)

| Crate | Versão / Origem | Papel |
|-------|-----------------|-------|
| `tauri` | `2.12` (`devtools`, `tray-icon`) | Shell desktop, IPC, janelas e bandeja do sistema |
| `elgato-streamdeck` | `0.14` (`async`) | Comunicação USB HID com dispositivos Elgato |
| `hidapi` | `2.6` | Acesso HID multiplataforma |
| `tokio` | `1.48` (`full`) | Runtime assíncrono |
| `tokio-tungstenite` | `0.28` | Servidor WebSocket para plugins e Property Inspectors |
| `tiny_http` | `0.12` | Servidor HTTP local para assets estáticos de plugins |
| `serde` / `serde_json` | `1.0` | Serialização JSON |
| `serde-inline-default` / `serde_with` | `1.0` / `3.16` | Defaults inline e `SerializeDisplay`/`DeserializeFromStr` |
| `dashmap` | `6.1` | Mapa concorrente thread-safe (`DEVICES`) |
| `image` | `0.25` (`bmp`, `jpeg`) | Decodificação e conversão de imagens para LCD/teclas |
| `streamdeck-strip-render` | git (`rev = 23fa1399`) | Renderização incremental da touchstrip (Stream Deck +) |
| `active-win-pos-rs` | `0.10` | Detecção de janela ativa para troca automática de perfil |
| `sysinfo` | `0.38` | Monitoramento de processos (`ApplicationsToMonitor`) |
| `json-patch` | `4.1` | Merge de `manifest.{os}.json` |
| `zip` | `6.0` | Extração de pacotes `.streamDeckPlugin` |
| `reqwest` | `0.13` | Cliente HTTP para catálogo/updates de plugins |
| `tauri-plugin-*` | `2.4`–`4.2` | `log`, `cors-fetch`, `single-instance`, `autostart`, `dialog`, `deep-link`, `aptabase` |

## 2. Frontend (`package.json` + Deno)

| Pacote | Versão | Papel |
|--------|--------|-------|
| `svelte` | `^4.2` | Framework reativo de UI |
| `@sveltejs/kit` / `@sveltejs/adapter-static` | `^2.50` / `^3.0` | Build SPA estático |
| `@tauri-apps/api` | `^2.12` | `invoke()` e `listen()` IPC |
| `@tauri-apps/plugin-dialog` / `deep-link` | `^2.6` / `^2.4` | Diálogos nativos e deep-linking |
| `tailwindcss` / `@tailwindcss/vite` | `^4.1` | Estilização utilitária |
| `phosphor-svelte` | `^2.0` | Biblioteca de ícones |
| `dompurify` / `marked` | `^3.3` / `^17.0` | Renderização segura de READMEs de plugins |

## 3. Plugin Starterpack (`plugins/com.amansprojects.starterpack.sdPlugin/Cargo.toml`)

- `openaction = "2.6"`, `enigo` (X11/Wayland/libei), `tokio = "1.48"`, `serde_json = "1.0"`.
