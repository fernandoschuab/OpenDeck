# Dicionário de Dados — OpenDeck

> Gerado por: `reversa-archaeologist`
> Data: `2026-11-27`

## 1. Entidades Principais (`src-tauri/src/shared.rs` & `src/lib/`)

| Entidade | Campo | Tipo Rust | Tipo TS | Obrigatório | Padrão / Observação |
|----------|-------|-----------|---------|-------------|---------------------|
| `DeviceInfo` | `id` | `String` | `string` | Sim | Prefixado (ex.: `sd-<serial>`) |
| `DeviceInfo` | `rows`, `columns`, `encoders`, `touchpoints`, `infobars`, `type` | `u8` | `number` | Sim | `touchpoints`/`infobars` default `0` |
| `Context` | `device`, `profile`, `controller` | `String` | `string` | Sim | `controller` ∈ `{"Keypad", "Encoder", "Infobar"}` |
| `Context` | `position` | `u8` | `number` | Sim | Índice físico no controlador |
| `ActionContext` | `device`, `profile`, `controller`, `position`, `index` | struct / string | `string` | Sim | Serializa `"{device}.{profile}.{controller}.{position}.{index}"` |
| `Profile` | `id` | `String` | `string` | Sim | Nome ou `"grupo/perfil"` |
| `Profile` | `keys`, `sliders`, `infobars` | `Vec<Option<ActionInstance>>` | `(ActionInstance \| null)[]` | Sim | `keys` inclui `rows * columns + touchpoints` |
| `ActionInstance` | `action`, `context`, `states`, `current_state`, `settings`, `children` | struct | objeto | Sim | `children` usado por `multiaction`/`toggleaction` |
| `ActionState` | `image`, `image_override`, `image_scale`, `background_colour`, `name`, `text`, `text_override`, `show`, `colour`, `stroke_colour`, `alignment`, `family`, `style`, `size`, `stroke_size`, `underline` | struct | objeto | Sim | Defaults via `ActionState::default()` |

## 2. Entidades de Persistência (`src-tauri/src/store/`)

| Entidade | Arquivo em Disco | Campos | Observação |
|----------|------------------|--------|------------|
| `DiskProfile` | `profiles/<device>/<profile>.json` | `keys`, `sliders`, `infobars` (`Vec<Option<DiskActionInstance>>`) | Sem `id`, `stale`, `device` ou `profile` nos contextos |
| `DiskActionContext` | Embutido em `DiskActionInstance.context` | `controller`, `position`, `index` | Serializa `"{controller}.{position}.{index}"` |
| `DeviceConfig` | `profiles/<device>.json` | `selected_profile: String` | Default `"Default"` |
| `Settings` | `settings.json` | `version`, `language`, `brightness`, `sleep_timeout_minutes`, `sleep_when_computer_locked`, `rotation`, `background`, `autolaunch`, `updatecheck`, `statistics`, `separatewine`, `developer`, `disableelgato` | Config global do app |
| `ApplicationProfiles` | `applications.json` | `HashMap<String, HashMap<String, String>>` | `app_name -> (device_id -> profile_id)` |
