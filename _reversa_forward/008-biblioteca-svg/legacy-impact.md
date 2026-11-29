# Impacto no legado — 008

| Arquivos | Tipo de impacto | Delta |
|---|---|---|
| `src-tauri/src/events/frontend/icon_library.rs`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` | delta-de-dados | Catálogo local em Store JSON com IDs estáveis e importação em lote. O parser XML já existente no lockfile passa a ser uma dependência direta. |
| `src-tauri/src/events/frontend/mod.rs`, `src-tauri/src/events/frontend/instances.rs`, `src-tauri/src/main.rs` | delta-de-contrato-externo | IPC lista e modifica o catálogo. Aplicar altera só a imagem do estado. |
| `src/components/IconLibrary.svelte`, `translations/en.json`, `translations/pt_BR.json` | componente-novo | Seletor com coleções, busca, miniaturas, importação múltipla e ações de gestão. |
| `src/components/InstanceEditor.svelte` | regra-alterada | A prévia usa aparência do estado. Aplicar grava uma cópia PNG com alfa pelo caminho de imagem existente. |

Verificação em 2026-11-28. 23 testes Rust, check e build Deno, fluxo com IPC simulado no Chromium e miniatura e tema no WebKit. Não houve ensaio no dispositivo físico.
