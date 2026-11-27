# Design: Execução de Ações e Plugins (`execucao-de-acoes-e-plugins`)

* **Roteamento:** `events/inbound/mod.rs` decodifica `InboundEventType` e valida `ActionContext` (`{device}.{profile}.{controller}.{position}.{index}`). 🟢
* **Processos:** `plugins/mod.rs` inicializa binários nativos, Node.js (`>= v20`), Wine ou Webviews ocultas. 🟢
* **Keypad/Encoder:** `events/outbound/keypad.rs` mantém `KEY_DOWN_TARGETS` para parear `keyDown`/`keyUp`. 🟢
