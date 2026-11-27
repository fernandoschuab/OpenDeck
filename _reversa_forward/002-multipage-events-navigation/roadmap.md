# Roadmap: Eventos, Comandos e Navegação Multipágina

> Identificador: `002-multipage-events-navigation`
> Data: `2026-11-27`
> Requirements: `_reversa_forward/002-multipage-events-navigation/requirements.md`
> Confidência: 🟢 CONFIRMADO, 🟡 INFERIDO, 🔴 LACUNA

## 1. Resumo da abordagem

Centralizaremos a troca de página em uma função assíncrona reutilizável `switch_page` em `src-tauri/src/events/frontend/profiles.rs`, invocável tanto por comandos Tauri da UI quanto por eventos físicos de teclado, mostrador e faixa de toque. Essa função salva pendências, emite `willDisappear` para instâncias e filhos da página anterior, limpa a tela do hardware (`clear_screen`), persiste `selected_page` em `DeviceStores`, emite `willAppear` para a nova página e dispara o evento Tauri `"page_changed"` para a WebView `"main"` (que permanece viva mesmo oculta na bandeja do sistema) redesenhar os `<canvas>` e enviar `update_image`. Adicionaremos comandos CRUD de página (`get_selected_page`, `set_selected_page`, `create_page`, `delete_page`, `rename_page`, `reorder_pages`) com reindexação atômica em duas fases dos diretórios `images/`. Registraremos três ações internas `opendeck.nextpage`, `opendeck.prevpage` e `opendeck.gotopage` em `CATEGORIES` (`shared.rs`) e trataremos `DeviceStateUpdate::TouchScreenSwipe` em `elgato.rs`.

## 2. Princípios aplicados

| Princípio | Como a feature se relaciona | Status |
|-----------|------------------------------|--------|
| `n/a (.reversa/principles.md ausente)` | Respeita padrão de comandos Tauri em `events/frontend/` e roteamento inbound/outbound existente. | respeita |

## 3. Decisões técnicas

| ID | Decisão | Justificativa | Alternativas descartadas | Confidência |
|----|---------|----------------|--------------------------|-------------|
| D-01 | Implementar ações de paginação como ações nativas `opendeck.*` (`opendeck.nextpage`, `opendeck.prevpage`, `opendeck.gotopage`) tratadas em `outbound/keypad.rs` e `outbound/encoder.rs` | Zero dependência do processo externo `starterpack`, zero latência WebSocket, suporte direto dentro de `Multi Action` e `Toggle Action` e acesso imediato ao estado de páginas. | Criar ações no plugin `starterpack` com novo evento WebSocket proprietário `switchPage` e whitelist hardcoded em `inbound/mod.rs`. | 🟢 |
| D-02 | Emitir evento Tauri `"page_changed"` (`{ device, profile, page }`) para a janela `"main"` sempre que o backend mudar de página | Como a renderização de botões reside em `Key.svelte` na WebView `"main"` (que fica oculta via `hide()` quando na bandeja), notificar `"main"` garante redesenho no hardware mesmo sem foco na UI. | Depender apenas de retorno do comando `invoke` do frontend (falharia quando a troca parte de botão físico ou swipe). | 🟢 |
| D-03 | Renomeação de diretórios `images/<device>/<profile>/` em duas etapas usando prefixo temporário `__reindex_<page>.*` durante `delete_page` e `reorder_pages` | Evita que trocar página `0` com página `1` sobrescreva `1.Keypad.0.0` antes de mover seu conteúdo original. | Renomear sequencialmente direto para o índice final (colide em `reorder_pages` quando `from_page > to_page`). | 🟢 |
| D-04 | Ações `nextpage`/`prevpage` e `dial_rotate` usam aritmética modular `(page + 1) % len` (*wrap-around*), enquanto `touchscreen_swipe` usa aritmética saturada nos limites `0..len-1` com limiar `|dx| >= 60 && |dx| > |dy|` | Atende exatamente às decisões de UX esclarecidas na Sessão 2026-11-27 e filtra toques curtos ou esbarrões verticais na faixa sensível ao toque. | Comportamento único para botões e swipe ou limiar menor sujeito a falsos positivos em `TouchTap`. | 🟢 |
| D-05 | Para `opendeck.gotopage`, armazenar `target_page: u8` (base 1 na UI, convertida para `0..9` ou armazenada base 0 `0..9` em `settings.page`) e emitir `show_alert` quando `page >= pages.len()` | Dá feedback visual imediato na própria tecla física caso a página alvo tenha sido removida posteriormente. | Falhar silenciosamente sem feedback visual ao usuário. | 🟢 |

## 4. Premissas

| Premissa | Origem (`requirements.md` seção) | Risco se errada |
|----------|----------------------------------|-----------------|
| Nenhuma premissa aberta (todas as dúvidas resolvidas na Sessão 2026-11-27). | Seção 9 | n/a |

## 5. Delta arquitetural

| Componente | Arquivo de origem no legado | Tipo de mudança | Resumo |
|------------|------------------------------|-----------------|--------|
| `shared::CATEGORIES` | `src-tauri/src/shared.rs` | `componente-novo` | Registra ações internas `opendeck.nextpage`, `opendeck.prevpage` e `opendeck.gotopage` + ícones estáticos correspondentes em `src-tauri/static/` / `static/opendeck/`. |
| `store::profiles` | `src-tauri/src/store/profiles.rs` | `regra-alterada` | Adiciona helpers `reindex_page_instances_and_images` para `create_page`, `delete_page`, `rename_page` e `reorder_pages`. |
| `events::frontend::profiles` + `main` | `src-tauri/src/events/frontend/profiles.rs`, `src-tauri/src/main.rs` | `contrato-novo` | Expõe comandos Tauri `get_selected_page`, `set_selected_page`, `create_page`, `delete_page`, `rename_page`, `reorder_pages` e função `switch_page` + evento `"page_changed"`. |
| `events::outbound::{keypad,encoder,will_appear}` | `src-tauri/src/events/outbound/{keypad.rs,encoder.rs,will_appear.rs}` | `regra-alterada` | Intercepta ações `opendeck.{nextpage,prevpage,gotopage}` em teclas, sub-ações de `Multi Action`/`Toggle Action` e mostradores; ignora envio WebSocket de `willAppear`/`willDisappear` para ações internas `opendeck.*`. |
| `elgato` + `events::inbound::devices` | `src-tauri/src/elgato.rs`, `src-tauri/src/events/inbound/devices.rs`, `src-tauri/src/events/inbound/mod.rs` | `regra-nova` | Captura `DeviceStateUpdate::TouchScreenSwipe`, valida `note_activity` e limiar horizontal `60px` e roteia para troca de página sem *wrap-around*. |

## 6. Delta no modelo de dados

- Resumo das mudanças: Sem mudança estrutural adicional em `Profile` além da feature `001`; define o schema `settings` da ação `opendeck.gotopage` (`{ "page": number }`, índice `0..9`) e payloads IPC Tauri de paginação.
- Detalhe completo em: `_reversa_forward/002-multipage-events-navigation/data-delta.md`

## 7. Delta de contratos externos

| Contrato | Tipo | Arquivo de detalhe |
|----------|------|--------------------|
| Comandos e Eventos IPC Tauri de Paginação + Evento Inbound `TouchscreenSwipe` | IPC / WebSocket interno | `_reversa_forward/002-multipage-events-navigation/interfaces/tauri-page-ipc.md` |

## 8. Plano de migração

n/a (novos comandos, eventos e ações nativas puramente aditivos sobre o modelo da feature `001`).

## 9. Riscos e mitigações

| Risco | Impacto | Probabilidade | Mitigação |
|-------|---------|---------------|-----------|
| Deadlock em `RwLock` (`DEVICE_STORES` / `PROFILE_STORES`) ao chamar `switch_page` de dentro de `key_up` ou `Multi Action` | alto | média | Liberar (`drop(locks)`) antes de chamar `switch_page` em `keypad.rs` e `encoder.rs`, exatamente como `Multi Action` já libera `locks` na linha 47 de `keypad.rs`. |
| Ações internas `opendeck.*` tentarem enviar `willAppear`/`willDisappear` para socket WebSocket inexistente `"opendeck"` enchendo `PLUGIN_QUEUES` | médio | alta | Filtrar `instance.action.plugin == "opendeck"` em `will_appear.rs` para não enfileirar mensagens WebSocket para o pseudo-plugin interno. |
| Deslize na faixa de toque enquanto dispositivo está em repouso (`device_sleep`) acordar tela e mudar de página ao mesmo tempo | baixo | média | Chamar `crate::device_sleep::note_activity(&device).await` no início de `touchscreen_swipe` e abortar se retornar `true` (padrão idêntico a `touchscreen_press`). |

## 10. Critério de pronto

- [ ] Todas as ações do `actions.md` marcadas `[X]`
- [ ] `cargo test` e `cargo check` em `src-tauri/` aprovados sem avisos/erros
- [ ] Testes unitários cobrindo reindexação de páginas (`delete_page`, `reorder_pages`), lógica modular vs saturada (`wrap-around` vs `swipe`) e filtro de `60px`
- [ ] `cross-check.md` (se executado) sem CRITICAL nem HIGH
- [ ] `regression-watch.md` gerado

## 11. Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-27 | Versão inicial gerada por `/reversa-plan` | reversa |
