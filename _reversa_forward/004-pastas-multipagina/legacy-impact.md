# Impacto no legado — 004

2026-11-28. `allowLegacyEdits=true` e `allowedPaths=[]`.

| Arquivo afetado | Componente | Tipo | Severidade | Justificativa |
|---|---|---|---|---|
| `src-tauri/src/shared.rs` | Modelo compartilhado e Store | delta-de-dados | HIGH | Persistência e endereçamento dependem de pasta e página estáveis. |
| `src-tauri/src/store/profiles.rs` | Modelo compartilhado e Store | delta-de-dados | HIGH | Persistência e endereçamento dependem de pasta e página estáveis. |
| `src-tauri/src/store/simplified_profile.rs` | Modelo compartilhado e Store | delta-de-dados | HIGH | Persistência e endereçamento dependem de pasta e página estáveis. |
| `src-tauri/src/events/frontend/profiles.rs` | IPC e ciclo de visibilidade | regra-nova | HIGH | Navegação e edição operam no conjunto de páginas escolhido. |
| `src-tauri/src/main.rs` | IPC e ciclo de visibilidade | regra-nova | HIGH | Navegação e edição operam no conjunto de páginas escolhido. |
| `src-tauri/src/elgato.rs` | Protocolo e hardware | delta-de-contrato-externo | HIGH | Eventos e renderização respeitam a localização selecionada. |
| `src-tauri/src/encoder_layouts.rs` | Protocolo e hardware | delta-de-contrato-externo | HIGH | Eventos e renderização respeitam a localização selecionada. |
| `src-tauri/src/events/frontend/instances.rs` | Protocolo e hardware | delta-de-contrato-externo | HIGH | Eventos e renderização respeitam a localização selecionada. |
| `src-tauri/src/events/inbound/devices.rs` | Protocolo e hardware | delta-de-contrato-externo | HIGH | Eventos e renderização respeitam a localização selecionada. |
| `src-tauri/src/events/outbound/devices.rs` | Protocolo e hardware | delta-de-contrato-externo | HIGH | Eventos e renderização respeitam a localização selecionada. |
| `src-tauri/src/events/outbound/encoder.rs` | Protocolo e hardware | delta-de-contrato-externo | HIGH | Eventos e renderização respeitam a localização selecionada. |
| `src-tauri/src/events/outbound/keypad.rs` | Protocolo e hardware | delta-de-contrato-externo | HIGH | Eventos e renderização respeitam a localização selecionada. |
| `src-tauri/src/events/outbound/will_appear.rs` | Protocolo e hardware | delta-de-contrato-externo | HIGH | Eventos e renderização respeitam a localização selecionada. |
| `README.md` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `src/components/DeviceSelector.svelte` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `src/components/DeviceView.svelte` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `src/components/FolderBar.svelte` | Editor Svelte | componente-novo | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `src/components/Key.svelte` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `src/components/PageBar.svelte` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `src/components/ParentActionView.svelte` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `src/components/ProfileManager.svelte` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `src/components/PropertyInspectorView.svelte` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `src/lib/Context.ts` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `src/lib/Profile.ts` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `src/lib/rendererHelper.ts` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `src/routes/+page.svelte` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `static/folder-back.svg` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `static/open-folder.svg` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `translations/en.json` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |
| `translations/pt_BR.json` | Editor Svelte | regra-nova | MEDIUM | Editor gerencia, configura e exibe pastas e suas páginas. |

## Delta por componente

O Store mantém o catálogo no perfil. Página de pasta tem identidade própria em disco e no protocolo, independentemente da ordem. Seleção de pasta fica em memória. Entrada, saída e paginação usam a mesma transição de visibilidade. A chave física de retorno é reservada. O renderizador verifica o endereço sob o mesmo lock da transição.

## Preservadas

- RN-DOM-01 e RN-DOM-02. Validação de propriedade e precedência da personalização seguem o contexto da ação.
- RN-DOM-04, RN-DOM-06 e RN-DOM-07. Store mantém esquema base e salvamento existente. Pasta aberta mantém o perfil ativo. Agrupamento de perfis continua disponível.

## Modificadas

- Glossário de Context e ActionContext. Localização inclui pasta e ID de página quando a ação vive numa pasta.
- Ciclo de vida de perfil. Visibilidade leva em conta o endereço completo da página e muda na entrada, saída e troca de página.
