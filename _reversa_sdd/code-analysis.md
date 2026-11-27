# Análise Técnica Consolidada — OpenDeck

> Gerado por: `reversa-archaeologist`
> Data: `2026-11-27`
> Nível de documentação: `detalhado`
> Confidência: 🟢 CONFIRMADO | 🟡 INFERIDO | 🔴 LACUNA

---

## 1. Módulo `shared_core` (`src-tauri/src/shared.rs`, `src-tauri/src/main.rs`)

* **Propósito:** Define tipos de domínio compartilhados (`DeviceInfo`, `Profile`, `Context`, `ActionContext`, `ActionInstance`, `ActionState`, `Action`, `Encoder`), registros globais (`DEVICES`, `CATEGORIES`) e inicialização Tauri (tray, single-instance, deep-links, loops de discovery e flush). 🟢
* **Estruturas e Contratos:**
  * `ActionContext`: serializa/desserializa via `Display`/`FromStr` no formato `{device}.{profile}.{controller}.{position}.{index}` (5 segmentos separados por `.`). 🟢
  * `Profile`: `{ id: String, keys: Vec<Option<ActionInstance>>, sliders: Vec<Option<ActionInstance>>, infobars: Vec<Option<ActionInstance>>, stale: bool }`. 🟢
  * `CATEGORIES`: inicializado com ações nativas `opendeck.multiaction` e `opendeck.toggleaction` (apenas `Keypad`, `supported_in_multi_actions: false`). 🟢
* **Fluxos Críticos (`main.rs`):**
  * `setup`: verifica downgrade de versão (`semver::Version`) exibindo erro fatal caso arquivos tenham sido criados por versão mais nova; dispara polling de hardware (`elgato::initialise_devices` a cada `10s`) e flush de perfis marcados `stale` (`SAVE_PROBE = 30s`). 🟢
  * `CloseRequested`: se `settings.background == true`, oculta a janela (`hide_window`) mantendo processo vivo na bandeja do sistema. 🟢

---

## 2. Módulo `store` (`src-tauri/src/store/`)

* **Propósito:** Persistência JSON atômica com recuperação de falhas e portabilidade de perfis entre dispositivos/SOs. 🟢
* **Algoritmo Atômico (`Store<T>` em `mod.rs`):**
  * `Store::new`: tenta validar `<id>.json` → `<id>.json.temp` → `<id>.json.bak`. **Atenção:** se todas falharem na desserialização, retorna `default` silenciosamente sem erro. 🟢
  * `Store::save`: escreve em `.json.temp` com file lock + `sync_data()`, renomeia atual para `.json.bak`, renomeia `.json.temp` para `.json` e remove `.json.bak`. 🟢
* **Portabilidade (`simplified_profile.rs`):**
  * `DiskActionContext` omite `device` e `profile` (`{controller}.{position}.{index}`) para que `<profile>.json` seja portátil. 🟢
  * `DiskActionInstance::from` extrai imagens `data:` para `<config_dir>/images/<device>/<profile>/<disk_context>/<state_idx>[-user].<ext>` e relativiza caminhos contra `config_dir`. 🟢
* **Gerenciamento (`profiles.rs`):**
  * `PROFILE_STORES` e `DEVICE_STORES` protegidos por `tokio::sync::RwLock` (`acquire_locks()` / `acquire_locks_mut()`). 🟢
  * `get_device_profiles` suporta exatamente 1 nível de subdiretório (`grupo/perfil`). 🟢

---

## 3. Módulo `events_frontend` (`src-tauri/src/events/frontend/`)

* **Propósito:** Exposição de comandos Tauri (`invoke`) consumidos pela WebView Svelte. 🟢
* **Principais fluxos:**
  * `profiles::set_selected_profile`: salva perfil pendente (`save_profile_now`), emite `willDisappear` para instâncias do perfil antigo, chama `clear_screen`, emite `willAppear` para novo perfil, salva e atualiza `DEVICE_STORES`. 🟢
  * `instances::create_instance` / `move_instance` / `remove_instance`: manipulam slots e sub-ações (`children`), copiam/removem diretórios `images/<device>/<profile>/<controller>.<pos>.<idx>` e persistem imediatamente. 🟢
  * `instances::update_image`: descarta atualizações caso `context.profile != selected_profile`. 🟢

---

## 4. Módulo `events_protocol` (`src-tauri/src/events/{inbound,outbound}/`)

* **Propósito:** Roteamento bidirecional compatível com Elgato Stream Deck SDK e OpenAction via WebSocket. 🟢
* **Segurança e Autenticação (`inbound/mod.rs`):**
  * Eventos por instância (`SetSettings`, `SetTitle`, `SetImage`, `SetState`, `ShowAlert`, `ShowOk`, `SendToPropertyInspector`) verificam `instance.action.plugin == uuid` do remetente. 🟢
  * `SwitchProfile` e `DeviceBrightness` são restritos a `com.amansprojects.starterpack.sdPlugin` e `opendeck_alternative_elgato_implementation`. 🟢
* **Execução Física (`outbound/keypad.rs`, `encoder.rs`):**
  * `KEY_DOWN_TARGETS: DashMap<(String, u8), Context>` garante que `keyUp` só dispare na mesma `(device, profile, controller, position)` do `keyDown`. 🟢
  * `opendeck.multiaction` executa `children` sequencialmente com `100ms` entre `keyDown`/`keyUp` e `delays[i]` configurável (`drop(locks)` antes do loop). 🟢
  * `opendeck.toggleaction` executa o filho em `current_state` e avança `current_state = (index + 1) % children.len()`. 🟢

---

## 5. Módulo `plugins` (`src-tauri/src/plugins/`)

* **Propósito:** Carregamento de manifestos (`manifest.json` + `manifest.{os}.json` via `json-patch`), execução de processos (Native, Node.js ≥ v20, Wine, WebView oculta) e servidor HTTP estático (`tiny_http` na porta `PORT_BASE + 2`). 🟢
* **Webserver (`webserver.rs`):**
  * Injeta script proxy em `|opendeck_property_inspector` para interceptar `window.open`, `window.fetch` (CORS via `postMessage` para o host) e `connectElgatoStreamDeckSocket`/`connectOpenActionSocket`. 🟢

---

## 6. Módulo `hardware_watchers` (`elgato.rs`, `application_watcher.rs`, `device_sleep.rs`, `power_events.rs`)

* **Propósito:** Comunicação USB HID (`elgato-streamdeck 0.14`), renderização de touchstrip (`encoder_layouts.rs`), controle de brilho/repouso (`device_sleep.rs`) e troca automática de perfil por janela ativa (`application_watcher.rs`). 🟢
* **Fluxo `elgato.rs`:**
  * Loop de leitura (`reader.read(100.0)`) despacha `ButtonDown/Up`, `TouchPointDown/Up`, `EncoderTwist/Down/Up`, `TouchScreenPress/LongPress`; variantes não mapeadas (como `TouchScreenSwipe`) caem em `_ => Ok(())`. 🟢
  * `update_image` decodifica base64, roteia para `set_button_image`, `write_lcd` (encoders 200x100), `write_lcd_fill` (infobar 248x58) ou `set_touchpoint_color` (cor média). 🟢
* **Watcher (`application_watcher.rs`):**
  * Poll a cada `1000ms` via `active-win-pos-rs`; se `selected_profile != mapped_profile`, emite `"switch_profile"` para a janela `"main"`. 🟢

---

## 7. Módulo `frontend_ui` (`src/`)

* **Propósito:** Interface visual de configuração em Svelte 4 + SvelteKit + Tailwind CSS v4. 🟢
* **Renderização de Imagens (`Key.svelte`, `rendererHelper.ts`):**
  * Desenha ícone, cor de fundo, texto, contorno, sublinhado, rotação e estado pressionado em `<canvas>` HTML5; após `setTimeout(..., 10)`, envia `canvas.toDataURL("image/jpeg")` para `invoke("update_image")`. 🟢
* **Property Inspectors (`PropertyInspectorView.svelte`):**
  * Monta um `<iframe>` por cada instância presente em `profile.keys` (+ `children`), `profile.sliders` e `profile.infobars`, alternando visibilidade via CSS `hidden`/`block!`. 🟢

---

## 8. Módulo `starterpack_plugin` (`plugins/com.amansprojects.starterpack.sdPlugin/`)

* **Propósito:** Plugin bundled padrão em Rust (`openaction`) fornecendo `SwitchProfile`, `RunCommand`, `InputSimulation`, `OpenUrl` e `DeviceBrightness`. 🟢
