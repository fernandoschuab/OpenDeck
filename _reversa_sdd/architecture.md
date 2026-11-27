# Arquitetura do Sistema — OpenDeck

> Gerado por: `reversa-architect`
> Data: `2026-11-27`
> Nível de documentação: `detalhado`

## 1. Visão Geral Arquitetural

OpenDeck é um host desktop **Tauri v2** que conecta dispositivos USB HID (`elgato-streamdeck`) a um ecossistema de plugins externos compatíveis com **Elgato Stream Deck SDK / OpenAction**. O backend Rust gerencia hardware, persistência JSON atômica, ciclos de vida de processos e roteamento WebSocket/HTTP; o frontend SvelteKit gerencia a interface de configuração, renderização `<canvas>` das teclas e `<iframe>` dos Property Inspectors.

## 2. Diagramas C4 e Modelo de Dados

* Contexto: [c4-context.md](c4-context.md)
* Containers: [c4-containers.md](c4-containers.md)
* Componentes: [c4-components.md](c4-components.md)
* Modelo de dados (ERD): [erd-complete.md](erd-complete.md)
* Matriz de impacto: [spec-impact-matrix.md](traceability/spec-impact-matrix.md)

## 3. Integrações Externas

* **USB HID (`elgato-streamdeck` / `hidapi`):** leitura assíncrona de teclas, touchpoints, dials e touchstrip; escrita de imagens JPEG/BMP e brilho. 🟢
* **Plugins WebSocket (`127.0.0.1:57116+`):** protocolo bidirecional JSON (`willAppear`, `keyDown/Up`, `dialRotate`, `setTitle`, `setImage`, `setSettings`, `sendToPlugin`). 🟢
* **GitHub Releases API & Catálogo OpenAction:** verificação de atualização do app (`api.github.com`) e download/instalação de plugins. 🟢
* **SO / Window Manager (`active-win-pos-rs`, `sysinfo`):** detecção de janela ativa (`1000ms`) e processos monitorados (`500ms`). 🟢

## 4. Dívidas Técnicas Identificadas

1. **Ausência de suíte de testes automatizados:** nenhum teste unitário ou de integração no repositório (`test_file_count: 0`). 🟢
2. **Montagem irrestrita de `<iframe>` em `PropertyInspectorView.svelte`:** monta simultaneamente um `<iframe>` + WebSocket para cada instância do perfil ativo. 🟢
3. **Fallback silencioso em `Store::new`:** erro de deserialização JSON retorna `default` sem preservar o arquivo antigo, risco de perda em schemas incompatíveis. 🟢
4. **Loop `active-win-pos-rs` dependente de X11/compositor no Linux:** comportamento limitado em sessões Wayland restritas. 🟡
