# Roadmap: Modelo de Dados e Persistência Multipágina

> Identificador: `001-multipage-core-store`
> Data: `2026-11-27`
> Requirements: `_reversa_forward/001-multipage-core-store/requirements.md`
> Confidência: 🟢 CONFIRMADO, 🟡 INFERIDO, 🔴 LACUNA

## 1. Resumo da abordagem

Introduziremos a struct `Page` em `src-tauri/src/shared.rs` agrupando `keys` (incluindo `touchpoints`), `sliders`, `infobars` e um `name: Option<String>` opcional, alterando `Profile` em memória para conter `pages: Vec<Page>` (limitado à constante `MAX_PAGES = 10`). Estenderemos `Context` e `ActionContext` com `pub page: u8` (`0..=9`), atualizando `Display`/`FromStr` de `ActionContext` para 6 segmentos (`device.profile.page.controller.position.index`) com leitura retrocompatível de 5 segmentos (`page = 0`). Na camada de disco (`src-tauri/src/store/simplified_profile.rs`), adotaremos esquema híbrido: a página `0` permanece nos campos raiz `keys`, `sliders` e `infobars` de `DiskProfile`, enquanto páginas `1..9` são gravadas em `#[serde(default, skip_serializing_if = "Vec::is_empty")] pub pages: Vec<DiskPage>`. Em `DeviceConfig` (`src-tauri/src/store/profiles.rs`), adicionaremos `selected_pages: HashMap<String, u8>` para persistir a página ativa por perfil em disco, além de isolar subdiretórios de imagens por página e bloquear renderizações atrasadas em `update_image`.

## 2. Princípios aplicados

| Princípio | Como a feature se relaciona | Status |
|-----------|------------------------------|--------|
| `n/a (.reversa/principles.md ausente)` | Sem arquivo de princípios cadastrado no repositório; aplicadas as convenções de sincronia e atomicidade do projeto. | respeita |

## 3. Decisões técnicas

| ID | Decisão | Justificativa | Alternativas descartadas | Confidência |
|----|---------|----------------|--------------------------|-------------|
| D-01 | `Profile` em memória usa `pages: Vec<Page>` (`1..=10`), mas `DiskProfile` usa esquema híbrido (Página `0` na raiz + `pages: Vec<DiskPage>` opcional para `1..9`) | Garante que perfis de 1 página gerem JSON idêntico ao upstream e que eventual downgrade para versão oficial preserve integralmente a Página `0` (evitando wipe silencioso em `Store::new`). | Substituir raiz por `pages: Vec<DiskPage>` com `#[serde(untagged)]` (causa perda total do arquivo ao abrir no OpenDeck oficial). | 🟢 |
| D-02 | `Context` e `ActionContext` recebem `page: u8` (`0..=9`); `ActionContext` serializa em 6 segmentos `device.profile.page.controller.position.index` | Mantém `ActionContext` como token opaco único para plugins WebSocket e evita colisão de estado/autenticação entre páginas. | Omitir `page` do `Context` e resolver página apenas pela tela ativa (quebra `setTitle`/`setImage` em background e `KEY_DOWN_TARGETS`). | 🟢 |
| D-03 | `FromStr` de `ActionContext` e `DiskActionContext` aceitam tanto formato novo (6 e 4 segmentos) quanto formato legado (5 e 3 segmentos, assumindo `page = 0`) | Preserva compatibilidade com JSONs antigos em disco sem script externo de migração destrutiva. | Migração obrigatória reescrevendo todos os contextos na inicialização sem fallback. | 🟢 |
| D-04 | Diretório de imagens customizadas passa a usar `<page>.<controller>.<position>.<index>` com fallback de leitura na Página `0` para `<controller>.<position>.<index>` | Impede que páginas `1..9` sobrescrevam ou apaguem imagens da Página `0`, sem quebrar ícones personalizados já salvos em perfis antigos. | Mover pastas antigas à força na primeira leitura (quebra compatibilidade com downgrade). | 🟢 |
| D-05 | Persistir página ativa por perfil em `DeviceConfig.selected_pages: HashMap<String, u8>` (`#[serde(default)]`) em `<config_dir>/profiles/<device>.json` | Mantém os arquivos `<profile>.json` portáteis entre dispositivos/usuários (propósito explícito de `simplified_profile.rs`) enquanto grava estado de navegação por dispositivo em disco. | Salvar `selected_page` dentro do próprio `<profile>.json` (sujaria diff do perfil a cada clique de navegação de página). | 🟢 |
| D-06 | Validar `context.profile == selected_profile && context.page == selected_page` em `events::frontend::instances::update_image` | Bloqueia chamadas `update_image` atrasadas pelo `setTimeout(..., 10)` do WebView após troca rápida de página. | Validar apenas `selected_profile` (deixa vazar ícones da página anterior no hardware). | 🟢 |

## 4. Premissas

| Premissa | Origem (`requirements.md` seção) | Risco se errada |
|----------|----------------------------------|-----------------|
| Nenhuma premissa aberta (todas as dúvidas foram esclarecidas na Sessão 2026-11-27). | Seção 9 | n/a |

## 5. Delta arquitetural

| Componente | Arquivo de origem no legado | Tipo de mudança | Resumo |
|------------|------------------------------|-----------------|--------|
| `shared` (Tipos centrais) | `src-tauri/src/shared.rs` | `regra-alterada` | Adiciona `MAX_PAGES = 10`, struct `Page`, campo `page: u8` em `Context`/`ActionContext` e substitui vetores soltos em `Profile` por `pages: Vec<Page>`. |
| `store::simplified_profile` | `src-tauri/src/store/simplified_profile.rs` | `contrato-alterado` | Adiciona `DiskPage`, campo `page: u8` em `DiskActionContext`, `pages` opcional em `DiskProfile` e fallback de imagens legadas na Página `0`. |
| `store::profiles` | `src-tauri/src/store/profiles.rs` | `regra-alterada` | Dimensiona/limpa todas as `pages` ao carregar perfil, adiciona `selected_pages` em `DeviceConfig` (com clamp `0..pages.len()`) e indexa `get_slot`/`get_slot_mut` por `context.page`. |
| `events::frontend::instances` | `src-tauri/src/events/frontend/instances.rs` | `regra-alterada` | Inclui `context.page` em `instance_images_dir` e valida `selected_page` em `update_image`. |
| Call-sites internos de `Profile`/`Context` | `src-tauri/src/events/{frontend/profiles.rs,inbound/devices.rs,outbound/keypad.rs,outbound/encoder.rs}` | `regra-alterada` | Adapta leituras diretas de `profile.keys`/`sliders`/`infobars` e construtores de `Context`/`ActionContext` para usar `selected_page` mantendo compilação limpa do workspace. |

## 6. Delta no modelo de dados

- Resumo das mudanças: `Profile` passa a agregar `pages: Vec<Page>` (`1..=10`), `Context` e `ActionContext` ganham `page: u8`, `DeviceConfig` ganha `selected_pages: HashMap<String, u8>` e `DiskProfile` adiciona `pages: Vec<DiskPage>` opcional para índices `1..9`.
- Detalhe completo em: `_reversa_forward/001-multipage-core-store/data-delta.md`

## 7. Delta de contratos externos

| Contrato | Tipo | Arquivo de detalhe |
|----------|------|--------------------|
| Schema JSON de Perfil e Contexto (`DiskProfile` / `ActionContext`) | arquivo | `_reversa_forward/001-multipage-core-store/interfaces/disk-profile-schema.md` |

## 8. Plano de migração

1. Na leitura de `<profile>.json` sem chave `"pages"`, `DiskProfile` reconstrói `pages[0]` a partir de `keys`, `sliders` e `infobars` da raiz (`#[serde(default)]` em `pages`).
2. Na leitura de `DiskActionContext` com 3 segmentos (`Keypad.4.0`) ou 5 segmentos (`sd-123.Default.Keypad.4.0`), `FromStr` atribui `page = 0`.
3. Na reconstrução de caminhos de imagem numéricos (`0.png`, `0-user.png`) da página `0`, verifica primeiro `images/<device>/<profile>/0.<controller>.<pos>.<idx>/` e faz fallback automático para o diretório legado `images/<device>/<profile>/<controller>.<pos>.<idx>/`.
4. Na leitura de `<device>.json` sem `"selected_pages"`, `#[serde(default)]` inicializa mapa vazio (equivalente a `page = 0` para qualquer perfil).

## 9. Riscos e mitigações

| Risco | Impacto | Probabilidade | Mitigação |
|-------|---------|---------------|-----------|
| Perfil contendo `.` no nome quebrar `FromStr` de `ActionContext` | alto | baixa | A UI já restringe nomes de perfil por regex `[a-zA-Z0-9_ ]+(\/[a-zA-Z0-9_ ]+)?`; ainda assim, parsear segmentos finais de trás para frente (`index`, `position`, `controller`, `page`) torna o parser imune a `.` em `profile`. |
| Exclusão/renomeação de perfil deixar órfã entrada em `DeviceConfig.selected_pages` | baixo | média | Limpar/atualizar chave correspondente em `selected_pages` dentro de `delete_profile` e `rename_profile`. |
| Dessincronização temporária com frontend TypeScript antes da feature `003` | médio | certa | Documentar explicitamente em `data-delta.md` os contratos JSON que `003-multipage-frontend-ui` espelhará em `src/lib/`. |

## 10. Critério de pronto

- [ ] Todas as ações do `actions.md` marcadas `[X]`
- [ ] `cargo test` e `cargo check` em `src-tauri/` aprovados sem erros
- [ ] Testes unitários cobrindo roundtrip `DiskProfile` (1 página vs múltiplas páginas), `ActionContext` legado/novo e clamp de `selected_page`
- [ ] `cross-check.md` (se executado) sem CRITICAL nem HIGH
- [ ] `regression-watch.md` gerado

## 11. Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-27 | Versão inicial gerada por `/reversa-plan` | reversa |
