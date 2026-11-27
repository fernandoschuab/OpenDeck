# Domínio e Regras de Negócio — OpenDeck

> Gerado por: `reversa-detective`
> Data: `2026-11-27`
> Confidência: 🟢 CONFIRMADO | 🟡 INFERIDO | 🔴 LACUNA

## 1. Glossário de Domínio

| Termo | Significado no OpenDeck |
|-------|------------------------|
| **Device** | Controlador físico (Elgato Stream Deck) ou virtual (plugin com `device_namespace`), identificado por `<prefix>-<serial>`. 🟢 |
| **Profile** | Configuração nomeada por dispositivo contendo vetores de slots (`keys`, `sliders`, `infobars`), persistida em `profiles/<device>/<id>.json`. 🟢 |
| **Folder (`grupo/perfil`)** | Agrupamento de perfis de **1 nível** separado por `/` no ID do perfil (`get_device_profiles`). 🟢 |
| **Context** | Endereço de um slot físico (`device`, `profile`, `controller`, `position`). 🟢 |
| **ActionContext** | Endereço único de uma instância (`{device}.{profile}.{controller}.{position}.{index}`), onde `index = 0` é o slot raiz e `index >= 1` são filhos de Multi/Toggle Action. 🟢 |
| **Property Inspector (PI)** | Interface HTML/JS de configuração de uma ação, servida via HTTP local (`PORT_BASE + 2`) em `<iframe>` e conectada por WebSocket separado. 🟢 |

## 2. Regras de Negócio Confirmadas e Inferidas

* **RN-DOM-01 (Isolamento de Contexto e Propriedade):** Um plugin só pode alterar estado, configurações ou PI de instâncias cujo `action.plugin` coincida com o UUID registrado em sua conexão WebSocket (`events/inbound/mod.rs`). 🟢
* **RN-DOM-02 (Proteção de Sobrescrita de Imagem/Texto do Usuário):** `image_override` e `text_override` têm precedência visual sobre `image` e `text` enviados por eventos de plugin (commit `772189c`). 🟢
* **RN-DOM-03 (Segurança de Rede Local):** Servidores WebSocket (`PORT_BASE`) e HTTP estático (`PORT_BASE + 2`) aceitam conexões exclusivamente em `127.0.0.1` (commit `a4cfec6`); arquivos fora de `config_dir` são bloqueados com HTTP `403`, exceto se `settings.developer == true`. 🟢
* **RN-DOM-04 (Persistência Portátil e Crash-Safe):** Arquivos `<profile>.json` omitem `device` e `profile` em `DiskActionContext` e usam `.json.temp` → `.json.bak` → `.json` atômico; porém `Store::new` retorna `default` se todas as versões falharem no parse JSON (`store/mod.rs`). 🟢
* **RN-DOM-05 (Proteção contra Downgrade):** `main.rs` compara `(major, minor)` de `PKG_VERSION` contra `settings.version`; se menor, exibe erro fatal e encerra para evitar corrupção de arquivos de versão mais nova. 🟢
* **RN-DOM-06 (Auto-switch por Janela Ativa):** `application_watcher.rs` consulta janela em foco a cada `1000ms` (commit `a5979da`), ignorando janelas do próprio OpenDeck, e emite `switch_profile` apenas quando `selected_profile != perfil_mapeado`. 🟢
* **RN-DOM-07 (Agrupamento de Perfis em 1 Nível):** `get_device_profiles` lê apenas raiz e subdiretórios diretos (`a/b`), não suportando subpastas aninhadas (`a/b/c`). 🟢
* **RN-DOM-08 (Ações Compostas e Multi-Actions):** `opendeck.multiaction` executa filhos sequencialmente com `100ms` entre pressionar/soltar e delay configurável; `opendeck.toggleaction` cicla estado `current_state` entre filhos a cada `keyUp`. 🟢
* **RN-DOM-09 (Despertar de Repouso):** Quando `device_sleep::note_activity` acorda um dispositivo adormecido ou o computador está bloqueado (`sleep_when_computer_locked`), o evento físico que causou o despertar é descartado (`return Ok(())`) para evitar acionamento acidental. 🟢
* **RN-DOM-10 (Symlinks de Perfis):** `Store::save` resolve `fs::canonicalize(&self.path)` para permitir compartilhamento de perfis entre dispositivos via symlinks (commit `f10df5d`). 🟢
