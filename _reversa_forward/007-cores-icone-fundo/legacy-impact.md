# Impacto no legado — 007

2026-11-28. A política local liberou as alterações.

| Arquivo afetado | Componente | Tipo | Delta |
|---|---|---|---|
| `src-tauri/src/shared.rs`, `src/lib/ActionState.ts` | Estado de ação | delta-de-dados | `icon_colour` é opcional por estado. Perfis anteriores mantêm sua aparência. |
| `src-tauri/src/events/frontend/instances.rs`, `src-tauri/src/main.rs` | Tauri e persistência | delta-de-contrato-externo | `set_action_colour` valida o alvo, altera um campo e salva a mudança. `update_image` aceita o PNG opcional do ícone do encoder. |
| `src/components/ActionColorPicker.svelte`, `src/lib/actionColours.ts`, `translations/en.json`, `translations/pt_BR.json` | Seletor de cores | componente-novo | Paleta com 130 cores e conversão sincronizada entre HLS e Hex. |
| `src/components/InstanceEditor.svelte`, `src/lib/rendererHelper.ts` | Editor e canvas | regra-alterada | A prévia usa rascunho local e máscara alfa reaproveitada. Aplicar grava um campo e Cancelar descarta o rascunho. |
| `src-tauri/src/encoder_layouts.rs`, `src-tauri/src/profile_picker.rs`, `src-tauri/src/events/outbound/encoder.rs` | Faixa touch | regra-alterada | Fundo fica atrás do layout. A coloração do ícone na faixa depende de um pixmap principal. Switch Profile recebe fundo e mantém as três linhas de texto. |

## Verificação

- 21 testes Rust passaram, incluindo leitura de estado legado e composição da faixa.
- Check e build Deno passaram. O teste de conversão percorreu 16.692 cores.
- Navegador com IPC simulado validou paleta, HLS e Hex, pixels da prévia, cancelamento, persistência por estado e PNG do encoder.
- WebKit confirmou contraste de 5,27:1 nos seletores de estado e alinhamento e 13,88:1 no Hex.
- Falta ensaio no Stream Deck físico.
