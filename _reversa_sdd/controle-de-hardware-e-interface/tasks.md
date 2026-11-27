# Tasks: Controle de Hardware e Interface (`controle-de-hardware-e-interface`)

| ID | Tarefa | Origem no Legado | Pronto quando | Confidência |
|----|--------|------------------|---------------|-------------|
| T-HW-01 | Loop HID e escrita em botões/LCD/touchpoints | `src-tauri/src/elgato.rs` | Dispositivos registram e atualizam visores | 🟢 |
| T-HW-02 | Renderização `<canvas>` e envio `update_image` | `src/components/Key.svelte`, `src/lib/rendererHelper.ts` | Imagens compostas aparecem na UI e no hardware | 🟢 |
| T-HW-03 | Repouso de dispositivos e bloqueio de tela | `src-tauri/src/device_sleep.rs`, `power_events.rs` | Dispositivos dormem e acordam sem acionar tecla | 🟢 |
