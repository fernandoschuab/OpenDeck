# Impacto no legado — 006

2026-11-28. `allowLegacyEdits=true` e `allowedPaths=[]`.

| Arquivo afetado | Componente | Tipo | Severidade | Justificativa |
|---|---|---|---|---|
| `src-tauri/src/events/frontend/profiles.rs` | Store e editor | regra-alterada | HIGH | O host aplica perfil existente e informa a seleção ao editor. |
| `src-tauri/src/events/inbound/misc.rs` | Store e editor | regra-alterada | HIGH | O host aplica perfil existente e informa a seleção ao editor. |
| `src-tauri/src/events/inbound/mod.rs` | Store e editor | regra-alterada | HIGH | O host aplica perfil existente e informa a seleção ao editor. |
| `src/components/DeviceSelector.svelte` | Store e editor | regra-alterada | HIGH | O host aplica perfil existente e informa a seleção ao editor. |
| `src/components/ProfileManager.svelte` | Store e editor | regra-alterada | HIGH | O host aplica perfil existente e informa a seleção ao editor. |
| `src-tauri/src/profile_picker.rs` | Host e faixa touch | componente-novo | HIGH | Mantém prévia e renderiza o nome e grupo na faixa. |
| `src-tauri/src/main.rs` | Host e faixa touch | componente-novo | HIGH | Mantém prévia e renderiza o nome e grupo na faixa. |
| `static/encoder_layouts/profile-picker.json` | Host e faixa touch | componente-novo | HIGH | Mantém prévia e renderiza o nome e grupo na faixa. |
| `src-tauri/src/elgato.rs` | Controle de hardware | regra-alterada | HIGH | Giros atualizam a prévia. O botão do encoder confirma. |
| `src-tauri/src/encoder_layouts.rs` | Controle de hardware | regra-alterada | HIGH | Giros atualizam a prévia. O botão do encoder confirma. |
| `src-tauri/src/events/outbound/encoder.rs` | Controle de hardware | regra-alterada | HIGH | Giros atualizam a prévia. O botão do encoder confirma. |
| `src-tauri/src/events/frontend/instances.rs` | Controle de hardware | regra-alterada | HIGH | Giros atualizam a prévia. O botão do encoder confirma. |
| `src-tauri/src/events/outbound/property_inspector.rs` | Inspetor | regra-alterada | MEDIUM | Seletores usam catálogo de perfis e dispositivos. |
| `src/components/PropertyInspectorView.svelte` | Inspetor | regra-alterada | MEDIUM | Seletores usam catálogo de perfis e dispositivos. |
| `src/components/SwitchProfileInspector.svelte` | Inspetor | regra-alterada | MEDIUM | Seletores usam catálogo de perfis e dispositivos. |
| `translations/en.json` | Inspetor | regra-alterada | MEDIUM | Seletores usam catálogo de perfis e dispositivos. |
| `translations/pt_BR.json` | Inspetor | regra-alterada | MEDIUM | Seletores usam catálogo de perfis e dispositivos. |
| `README.md` | Documentação | regra-nova | LOW | Documenta uso em teclas e rodas. |

## Delta por componente

O host controla o destaque da roda por ActionContext, desenha o perfil na faixa e confirma um destino existente. O inspetor lê as opções do host. O UUID do Starter Pack e o formato do perfil permanecem legíveis.

## Preservadas

RN-DOM-04, RN-DOM-06 e RN-DOM-07. Store, troca automática por aplicativo e agrupamento permanecem. A tecla convencional aplica o destino salvo.

## Modificadas

A roda percorre perfis sem aplicar no giro. O inspetor do host usa seletores de dispositivo e perfil. A troca programática informa o estado já aplicado ao editor.
