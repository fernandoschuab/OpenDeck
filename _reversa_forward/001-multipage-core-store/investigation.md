# Investigation: Modelo de Dados e Persistência Multipágina

> Identificador: `001-multipage-core-store`
> Data: `2026-11-27`

## 1. Mecanismo atual de persistência (`Store<T>` e `simplified_profile.rs`)

No código atual do OpenDeck:
- `Store::new` (`src-tauri/src/store/mod.rs`) tenta validar `<id>.json`, `<id>.json.temp` e `<id>.json.bak` via `T::from_value`. Se todas falharem por erro de schema `serde`, retorna `Ok(Self { path, value: default })` **sem erro** e `ProfileStores::get_profile_store_mut` chama `store.save()` em seguida, sobrescrevendo o arquivo em disco.
- Por essa razão, **qualquer quebra incompatível na raiz de `DiskProfile`** destruiria perfis caso o usuário abrisse os arquivos numa versão anterior do aplicativo.
- O formato híbrido (Página `0` mantida em `keys`, `sliders`, `infobars` na raiz + `pages: Vec<DiskPage>` com `skip_serializing_if = "Vec::is_empty"` para páginas `1..9`) garante compatibilidade bidirecional segura.

## 2. Formato de `ActionContext` e `DiskActionContext`

- Em memória (`shared.rs`), `ActionContext` usa `serde_with::SerializeDisplay` e `DeserializeFromStr`. Esse mesmo formato string é enviado por WebSocket aos plugins Elgato SDK/OpenAction como campo `"context"`.
- No protocolo Elgato Stream Deck SDK, `"context"` é especificado como identificador opaco por instância visível; coordenadas físicas vão em `payload.coordinates`. Portanto, expandir `"sd-XX.Default.Keypad.0.0"` para `"sd-XX.Default.0.Keypad.0.0"` mantém 100% de compatibilidade com plugins compilados.
- Fazer parse dos 4 últimos segmentos a partir do fim (`rsplitn` ou indexação reversa `len - 4..len`) evita ambiguidade e permite distinguir com exatidão strings de 5 segmentos (legado sem `page`) e 6 segmentos (novo com `page`).

## 3. Persistência de `selected_page` sem poluir `Profile`

- `Profile` representa o layout transferível de teclas/mostradores; `DeviceConfig` (`profiles/<device_id>.json`) já armazena estado local de seleção (`selected_profile: String`).
- Adicionar `#[serde(default)] pub selected_pages: HashMap<String, u8>` em `DeviceConfig` evita regravar o arquivo pesado `<profile>.json` (e regenerar imagens em `DiskActionInstance::from`) a cada simples troca de página! Trocar de página grava apenas os poucos bytes de `<device_id>.json`.

## 4. Diretórios de imagens e condição de corrida em `update_image`

- `DiskActionInstance::from` extrai imagens `data:` para `<config_dir>/images/<device>/<profile>/<disk_context>/<state_index>.<ext>`.
- Com `DiskActionContext` formatando `{page}.{controller}.{position}.{index}`, cada página ganha subpasta isolada (`0.Keypad.0.0`, `1.Keypad.0.0`, etc.).
- Para não quebrar imagens existentes de perfis antigos (que estão em `Keypad.0.0/`), `DiskActionInstance::into_action_instance` verifica se `0.<controller>.<pos>.<idx>/<img_file>` existe; quando ausente na página `0`, verifica `<controller>.<pos>.<idx>/<img_file>` antes de reconstruir o caminho.
- Em `events/frontend/instances.rs`, `update_image` é chamado assincronamente pelo `<canvas>` do frontend após `setTimeout(..., 10)`. Comparar `context.profile` **e** `context.page` contra `DeviceStores` elimina escrita atrasada no hardware após mudança rápida de página.
