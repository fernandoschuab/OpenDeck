# Investigation: Eventos, Comandos e Navegação Multipágina

> Identificador: `002-multipage-events-navigation`
> Data: `2026-11-27`

## 1. Fluxo de eventos de visibilidade e bloqueio de Locks

- Em `src-tauri/src/events/frontend/profiles.rs`, `set_selected_profile` adquire `acquire_locks_mut().await` e executa `will_disappear` seguido de `clear_screen` e `will_appear`.
- Em `src-tauri/src/events/outbound/will_appear.rs`, eventos são enviados via `send_to_plugin(&instance.action.plugin, ...)`. Para ações `opendeck.multiaction` e `opendeck.toggleaction`, `profiles.rs` já evita chamar `will_appear` no pai; porém em `devices.rs` (linhas 39 e 72) `will_appear` é chamado para toda instância. Garantir em `will_appear.rs` que `if instance.action.plugin == "opendeck"` apenas propague aos `children` (quando existirem) e retorne `Ok(())` evita acumular mensagens órfãs em `PLUGIN_QUEUES["opendeck"]` para `nextpage`, `prevpage` e `gotopage`.
- Em `keypad.rs` e `encoder.rs`, `locks` está aberto como escrita (`acquire_locks_mut`) durante `key_up` / `dial_rotate`. Para invocar `switch_page` sem deadlock em `tokio::sync::RwLock` (que não é reentrante), deve-se extrair a intenção de navegação, fazer `drop(locks)` e chamar `switch_page`.

## 2. TouchScreenSwipe na crate `elgato-streamdeck` v0.14

- A crate `elgato-streamdeck = "0.14"` emite `DeviceStateUpdate::TouchScreenSwipe((u16, u16), (u16, u16))` nos modelos `Kind::Plus` (800×100 px) e `Kind::PlusXl`.
- Coordenada `x = 0` é a borda esquerda e `x = 800` é a borda direita.
- Quando o usuário puxa a próxima página da direita para a esquerda (gesto natural de carrossel), `start_x > end_x` (`dx = end_x as i32 - start_x as i32 < 0`). Portanto:
  - `dx <= -60 && dx.abs() > dy.abs()` → avança página (`min(page + 1, len - 1)`).
  - `dx >= 60 && dx.abs() > dy.abs()` → volta página (`page.saturating_sub(1)`).
- Também adicionaremos `InboundEventType::TouchscreenSwipe` em `events/inbound/mod.rs` para manter simetria com plugins de dispositivos alternativos (`DEVICE_NAMESPACES`).

## 3. Reindexação segura de contextos e pastas de imagem

- Quando a página `1` de `[0, 1, 2]` é removida, a antiga página `2` vira `1`:
  - Em memória: todo `instance.context.page` (e de `instance.children`) naquela página muda para `1`.
  - Em disco: pastas `images/<device>/<profile>/2.<controller>.<pos>.<idx>` devem virar `1.<controller>.<pos>.<idx>`, e caminhos absolutos reconstruídos dentro de `state.image` / `state.image_override` das instâncias em memória também devem ser atualizados para refletir o novo prefixo!
- Usar duas passadas (1ª passada: mover pastas afetadas para `__reindex_<new_page>.<controller>.<pos>.<idx>`; 2ª passada: remover `__reindex_`) resolve tanto `delete_page` quanto `reorder_pages` em qualquer direção sem risco de colisão.
