# Impacto no legado — 009

| Origem | Arquivos do projeto | Tipo | Delta |
|---|---|---|---|
| `_reversa_sdd/code-analysis.md#8-módulo-starterpack_plugin` | `plugins/com.amansprojects.starterpack.sdPlugin/src/input_simulation.rs` | regra-alterada | O parser RON atende execução e edição. Validar e gerar sequências são operações sem simulação física. Erros durante a execução chegam ao inspector. |
| `_reversa_sdd/code-analysis.md#8-módulo-starterpack_plugin` | `plugins/com.amansprojects.starterpack.sdPlugin/assets/propertyInspector/inputSimulation.html`, `inputSimulation.css`, `inputSimulation.js` | componente-novo | Inspector com Blocos, Código e seleção de gatilho. O texto existente é preservado até aplicação explícita. |
| `_reversa_sdd/architecture.md#3-integrações-externas` | `src-tauri/src/plugins/info_param.rs` | delta-de-contrato-externo | A configuração do idioma OpenDeck é exposta como `application.openDeckLanguage`, com o campo de compatibilidade `language` preservado. |

Verificação em 2026-12-03. Três testes Rust, compilação do Starter Pack e do host, check e lint Deno, detector Impeccable e fluxo em WebKitGTK de 620 e 334 px usando o plugin Rust real e um simulador de transporte/persistência do host. O teste cobriu dois gatilhos de tecla, quatro de encoder, edição, atalho composto, código inválido, reabertura e navegação por teclado. Validação física pendente.
