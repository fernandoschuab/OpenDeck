# Inventário do Projeto — OpenDeck

> Gerado por: `reversa-scout`
> Data: `2026-11-27`
> Nível de documentação: `detalhado`

## 1. Visão Geral

- **Aplicação:** OpenDeck (`v2.14.2`, `GPL-3.0-or-later`) — controlador desktop para dispositivos Elgato Stream Deck e compatíveis com protocolo Stream Deck SDK / OpenAction.
- **Arquitetura:** Aplicação desktop **Tauri v2** com backend **Rust** (`src-tauri/`) e frontend **SvelteKit + TypeScript + Tailwind CSS v4** (`src/`), empacotada via **Deno** (`deno.json`, `package.json`).
- **Gerenciador de pacotes:** Deno (`deno.json`, `deno.lock`) + Cargo (`src-tauri/Cargo.toml`, `plugins/.../Cargo.toml`).

## 2. Linguagens e Contagem de Arquivos (código-fonte)

| Linguagem | Extensões | Arquivos |
|-----------|-----------|----------|
| Rust | `.rs` | 45 |
| Svelte | `.svelte` | 17 |
| TypeScript | `.ts` | 16 |
| HTML / CSS | `.html`, `.css` | 9 |
| JSON / TOML | `.json`, `.toml` | 3+ |

## 3. Estrutura de Diretórios Principais

- `src-tauri/src/` — Backend Rust (39 arquivos `.rs`):
  - `main.rs`, `shared.rs`, `elgato.rs`, `encoder_layouts.rs`, `device_sleep.rs`, `application_watcher.rs`, `power_events.rs`, `zip_extract.rs`
  - `store/` — Persistência JSON atômica (`mod.rs`, `profiles.rs`, `simplified_profile.rs`)
  - `events/frontend/` — Comandos Tauri (`mod.rs`, `instances.rs`, `plugins.rs`, `profiles.rs`, `property_inspector.rs`, `settings.rs`)
  - `events/inbound/` — Mensagens WebSocket/HID recebidas (`mod.rs`, `devices.rs`, `misc.rs`, `property_inspector.rs`, `settings.rs`, `states.rs`)
  - `events/outbound/` — Mensagens enviadas a plugins/hardware (`mod.rs`, `applications.rs`, `deep_link.rs`, `devices.rs`, `encoder.rs`, `keypad.rs`, `misc.rs`, `property_inspector.rs`, `settings.rs`, `states.rs`, `will_appear.rs`)
  - `plugins/` — Ciclo de vida de plugins e servidor HTTP estático (`mod.rs`, `manifest.rs`, `info_param.rs`, `webserver.rs`)
- `src/` — Frontend SvelteKit + TypeScript:
  - `routes/` (`+layout.ts`, `+layout.svelte`, `+page.svelte`)
  - `components/` (15 componentes Svelte: `DeviceView`, `Key`, `ProfileManager`, `PropertyInspectorView`, `ParentActionView`, `ActionList`, `DeviceSelector`, `InstanceEditor`, `PluginManager`, `PluginDetails`, `ListedPlugin`, `SettingsView`, `Popup`, `Tooltip`, `NoDevicesDetected`)
  - `lib/` (14 módulos TS: tipos espelhados de `shared.rs`, `i18n.ts`, `ports.ts`, `propertyInspector.ts`, `rendererHelper.ts`, `settings.ts`, `shims.ts`, `singletons.ts`)
- `plugins/com.amansprojects.starterpack.sdPlugin/` — Plugin nativo padrão em Rust (`openaction` crate) com ações de sistema (`switch_profile`, `run_command`, `input_simulation`, `open_url`, `device_brightness`).
- `static/` — Imagens padrão (`multi-action.png`, `toggle-action.png`, `ok.png`, `alert.png`), layouts de encoder (`encoder_layouts/*.json`) e fontes (`fonts/*.ttf`).
- `translations/` — Arquivos de localização (`en.json`, `pt_BR.json`, `de.json`, `ko.json`, `sv.json`, `uk.json`).

## 4. Pontos de Entrada, Configurações e CI/CD

- **Entry points:** `src-tauri/src/main.rs` (backend Tauri + tray + WebSocket), `src/routes/+page.svelte` (SPA frontend), `plugins/com.amansprojects.starterpack.sdPlugin/src/main.rs` (plugin starterpack).
- **Configuração:** `src-tauri/tauri.conf.json` (+ `.linux.conf.json`, `.windows.conf.json`), `deno.json`, `package.json`, `svelte.config.ts`, `tsconfig.json`, `vite.config.ts`.
- **Scripts (`package.json`):** `dev` (`vite dev`), `build` (`vite build`), `check` (`svelte-kit sync && svelte-check`), `tauri`, `format` (`prettier --write .`).
- **CI/CD:** `.github/workflows/publish.yml`.
- **Banco de dados:** Ausente (persistência baseada em arquivos JSON locais via `Store<T>`).
- **Testes automatizados:** Nenhum diretório/arquivo de teste unitário dedicado encontrado no inventário inicial (`test_file_count: 0`).
