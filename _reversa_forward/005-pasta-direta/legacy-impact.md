# Impacto no legado — 005

2026-11-28. `allowLegacyEdits=true` e `allowedPaths=[]`.

| Arquivo afetado | Componente | Tipo | Severidade | Justificativa |
|---|---|---|---|---|
| `src-tauri/src/events/frontend/folder_keys.rs` | Host e Store | componente-novo | HIGH | Cria ou duplica pasta ao configurar a tecla. |
| `src-tauri/src/events/frontend/instances.rs` | Host e Store | regra-alterada | HIGH | Cria ou duplica pasta ao configurar a tecla. |
| `src-tauri/src/events/frontend/mod.rs` | Host e Store | regra-alterada | HIGH | Cria ou duplica pasta ao configurar a tecla. |
| `src-tauri/src/shared.rs` | Host e Store | regra-alterada | HIGH | Cria ou duplica pasta ao configurar a tecla. |
| `src-tauri/src/events/frontend/profiles.rs` | Host e Store | regra-alterada | HIGH | A última referência determina a exclusão. |
| `src-tauri/src/events/frontend/plugins.rs` | Host e Store | regra-alterada | HIGH | A última referência determina a exclusão. |
| `src-tauri/src/main.rs` | Host e Store | regra-alterada | HIGH | A última referência determina a exclusão. |
| `src/components/ActionList.svelte` | Editor Svelte | delta-de-contrato-externo | MEDIUM | Aplica alterações de catálogo e confirmação. |
| `src/components/DeviceView.svelte` | Editor Svelte | delta-de-contrato-externo | MEDIUM | Aplica alterações de catálogo e confirmação. |
| `src/components/Key.svelte` | Editor Svelte | delta-de-contrato-externo | MEDIUM | Aplica alterações de catálogo e confirmação. |
| `src/components/PageBar.svelte` | Editor Svelte | delta-de-contrato-externo | MEDIUM | Aplica alterações de catálogo e confirmação. |
| `src/components/ParentActionView.svelte` | Editor Svelte | delta-de-contrato-externo | MEDIUM | Aplica alterações de catálogo e confirmação. |
| `src/lib/Profile.ts` | Editor Svelte | delta-de-contrato-externo | MEDIUM | Aplica alterações de catálogo e confirmação. |
| `README.md` | Editor e documentação | regra-alterada | MEDIUM | Nome e abertura no inspetor. Gerenciador mantém acesso legado. |
| `src/components/FolderBar.svelte` | Editor e documentação | regra-alterada | MEDIUM | Nome e abertura no inspetor. Gerenciador mantém acesso legado. |
| `src/components/FolderInspector.svelte` | Editor e documentação | componente-novo | MEDIUM | Nome e abertura no inspetor. Gerenciador mantém acesso legado. |
| `src/components/PropertyInspectorView.svelte` | Editor e documentação | regra-alterada | MEDIUM | Nome e abertura no inspetor. Gerenciador mantém acesso legado. |
| `translations/en.json` | Editor e documentação | regra-alterada | MEDIUM | Nome e abertura no inspetor. Gerenciador mantém acesso legado. |
| `translations/pt_BR.json` | Editor e documentação | regra-alterada | MEDIUM | Nome e abertura no inspetor. Gerenciador mantém acesso legado. |

## Delta por componente

O host cria e copia tecla e catálogo juntos. O ID por perfil torna as ações copiadas independentes. A exclusão verifica referências restantes e confirma pastas com ações antes de alterar o arquivo. A interface recebe a alteração do catálogo no mesmo retorno IPC.

## Preservadas

RN-DOM-01, RN-DOM-04, RN-DOM-06 e RN-DOM-07. IDs e formatos persistidos da feature 004 continuam legíveis. Mover a tecla conserva a pasta.

## Modificadas

O adendo 004 descrevia criação e vínculo separados. O fluxo comum cria a pasta ao configurar uma tecla. A última referência passa a definir a eliminação. O gerenciador dá acesso a pastas antigas sem tecla.
