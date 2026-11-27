# Design: Controle de Hardware e Interface (`controle-de-hardware-e-interface`)

* **Hardware:** `elgato.rs` mapeia `ButtonDown/Up`, `TouchPointDown/Up`, `EncoderTwist/Down/Up`, `TouchScreenPress/LongPress`; `encoder_layouts.rs` renderiza touchstrip via `streamdeck-strip-render`. 🟢
* **UI Svelte:** `DeviceView.svelte` exibe grid por `rows`/`columns`/`encoders`/`touchpoints`/`infobars`; `PropertyInspectorView.svelte` hospeda `<iframe>`s por instância. 🟢
