# Roadmap: Interface Visual e Sincronização Multipágina

> Identificador: `003-multipage-frontend-ui`
> Data: `2026-11-27`
> Requirements: `_reversa_forward/003-multipage-frontend-ui/requirements.md`
> Confidência: 🟢 CONFIRMADO, 🟡 INFERIDO, 🔴 LACUNA

## 1. Resumo da abordagem

Espelharemos os tipos multipágina em TypeScript (`src/lib/Context.ts` e `src/lib/Profile.ts`, adicionando helper `parseActionContext` para eliminar `.split(".")` frágeis em `Key.svelte` e `PropertyInspectorView.svelte`). Manteremos um mapa reativo `selectedPages: { [deviceId: string]: number }` em `+page.svelte` sincronizado na inicialização (`get_selected_page`), na troca de perfil e pelo listener Tauri `"page_changed"`. Criaremos o componente `PageBar.svelte` abaixo da grade em `DeviceView.svelte` com abas `1..N` (ou `N · nome`), renomeação inline por duplo clique/menu contextual, botão `+` (até `10`), reordenação por arraste de aba, hover de `350ms` para trocar página ao arrastar uma tecla entre páginas e exclusão condicional (usando `ask` de `@tauri-apps/plugin-dialog` somente se houver slot não nulo na página). Por fim, filtraremos `PropertyInspectorView.svelte` para montar `<iframe>` apenas das instâncias da página ativa e renderizar seletor nativo para `opendeck.gotopage`.

## 2. Princípios aplicados

| Princípio | Como a feature se relaciona | Status |
|-----------|------------------------------|--------|
| `n/a (.reversa/principles.md ausente)` | Segue sincronização estrita Rust ↔ TypeScript (`src/lib/`), Tailwind CSS v4, acessibilidade ARIA e sistema estrito de traduções `translations/en.json`. | respeita |

## 3. Decisões técnicas

| ID | Decisão | Justificativa | Alternativas descartadas | Confidência |
|----|---------|----------------|--------------------------|-------------|
| D-01 | Centralizar parsing de strings `ActionContext` em helper `parseActionContext(ctx: string)` em `src/lib/Context.ts` | Substitui `split[2]`, `split[3]`, `split[4]` hardcoded em `PropertyInspectorView.svelte` e templates em `Key.svelte`, suportando de forma única 6 segmentos (`device.profile.page.controller.position.index`). | Atualizar índices numéricos avulsos espalhados nos componentes Svelte (propenso a bugs silenciosos). | 🟢 |
| D-02 | Filtrar `instances` em `PropertyInspectorView.svelte` exclusivamente por `profile.pages[selectedPage]` e incluir painel nativo Svelte quando `$inspectedInstance` apontar para `opendeck.gotopage` | Impede criação de até `320` iframes simultâneos em perfis de 10 páginas e dispensa criar arquivo HTML externo + WebSocket apenas para um `<select>` da ação `opendeck.gotopage`. | Montar iframes de todas as páginas ou criar um Property Inspector HTML com WebSocket para `opendeck.gotopage`. | 🟢 |
| D-03 | Suportar drag-and-drop de ação entre páginas guardando `sourcePage` no `dataTransfer` (`handleDragStart`) e trocando de página após `350ms` de `dragenter`/`dragover` numa aba de `PageBar.svelte` | Reaproveita o comando `move_instance` existente (que já aceita `source: Context` e `destination: Context` com `page` diferentes!) sem estado extra no backend. | Restringir movimentação entre páginas apenas a Copiar/Colar. | 🟢 |
| D-04 | Usar `ask()` de `@tauri-apps/plugin-dialog` na exclusão somente quando `page.keys.some(Boolean) \|\| page.sliders.some(Boolean) \|\| page.infobars.some(Boolean)` | Atende exatamente ao esclarecimento da Sessão 2026-11-27 usando a dependência de diálogo já instalada no projeto (`ProfileManager.svelte`). | Criar modal customizado redundante ou confirmar páginas vazias. | 🟢 |
| D-05 | Somar `+ 48px` em `idealHeight` em `DeviceSelector.svelte` | Acomoda `PageBar.svelte` abaixo de `DeviceView.svelte` sem espremer a grade nem cortar os touchpoints/mostradores. | Manter altura mínima antiga causando overflow vertical na grade padrão de 15 teclas. | 🟡 |

## 4. Premissas

| Premissa | Origem (`requirements.md` seção) | Risco se errada |
|----------|----------------------------------|-----------------|
| Nenhuma premissa aberta (todas as dúvidas resolvidas na Sessão 2026-11-27). | Seção 9 | n/a |

## 5. Delta arquitetural

| Componente | Arquivo de origem no legado | Tipo de mudança | Resumo |
|------------|------------------------------|-----------------|--------|
| Tipos espelhados TS (`Context`, `Profile`) | `src/lib/Context.ts`, `src/lib/Profile.ts` | `regra-alterada` | Adiciona `page: number` em `Context`, helpers `formatActionContext`/`parseActionContext`, tipo `Page` e `pages: Page[]` em `Profile`. |
| Barra de paginação (`PageBar`) | `src/components/PageBar.svelte` | `componente-novo` | Novo componente Svelte com abas `1..N` (`N · nome`), duplo clique/menu para renomear, `+` até `10`, reordenação, exclusão condicional e hover `350ms` em drag-and-drop. |
| Visualização do dispositivo e sub-ações | `src/components/DeviceView.svelte`, `src/components/Key.svelte`, `src/components/ParentActionView.svelte` | `regra-alterada` | Indexa `profile.pages[selectedPage]`, propaga `page` em `Context`, suporta `sourcePage` no drag-and-drop entre páginas e integra `PageBar.svelte`. |
| Painel de propriedades (`PropertyInspectorView`) | `src/components/PropertyInspectorView.svelte` | `regra-alterada` | Restringe iframes à página ativa, usa `parseActionContext` e renderiza seletor nativo (`1..10`) para `opendeck.gotopage` salvando via comando de atualização de `settings`. |
| Orquestração de estado e janela | `src/routes/+page.svelte`, `src/components/DeviceSelector.svelte`, `src/components/ProfileManager.svelte` | `regra-alterada` | Gerencia `selectedPages[device]`, escuta `"page_changed"`, limpa `$inspectedInstance`/`$inspectedParentAction`/`$openContextMenu` na troca de página e ajusta `idealHeight`. |
| Internacionalização | `translations/en.json` (+ `pt_BR.json` / `pt.json` conforme presente) | `regra-alterada` | Adiciona strings `page_bar.*` e `goto_page.*` garantindo zero falha em `translate()` (`src/lib/i18n.ts`). |

## 6. Delta no modelo de dados

- Resumo das mudanças: Atualização dos tipos TypeScript `Context` e `Profile` (`Page`) em `src/lib/` para espelhar `src-tauri/src/shared.rs`, além do payload `dataTransfer` de arraste (`page`) no navegador.
- Detalhe completo em: `_reversa_forward/003-multipage-frontend-ui/data-delta.md`

## 7. Delta de contratos externos

| Contrato | Tipo | Arquivo de detalhe |
|----------|------|--------------------|
| `n/a (consome IPC Tauri já definido em 002-multipage-events-navigation)` | n/a | n/a |

## 8. Plano de migração

n/a (camada visual sem estado próprio persistido fora do backend).

## 9. Riscos e mitigações

| Risco | Impacto | Probabilidade | Mitigação |
|-------|---------|---------------|-----------|
| Chave de tradução ausente em `translations/en.json` lançar `Error("no translation found...")` em `src/lib/i18n.ts` | alto | média | Cadastrar todas as chaves novas primeiro em `translations/en.json` (locale de fallback obrigatório) antes de referenciá-las nos componentes Svelte. |
| `$inspectedParentAction` aberto (`Multi Action`) ficar apontando para página antiga quando usuário troca de página pelo hardware | médio | média | No listener `"page_changed"` e em `setPage`, limpar `$inspectedInstance = null`, `$inspectedParentAction = null` e `$openContextMenu = null`. |
| Edição de `settings.page` na UI nativa de `opendeck.gotopage` precisar persistir no backend sem WebSocket de Property Inspector | médio | baixa | Expor/usar comando Tauri simples `set_instance_settings(context, settings)` (ou atualizar no `profiles.rs`/`instances.rs`) para salvar `settings` direto do painel nativo. |

## 10. Critério de pronto

- [ ] Todas as ações do `actions.md` marcadas `[X]`
- [ ] `deno task check` (ou `svelte-check` / `vite build`) aprovado sem erros TypeScript ou Svelte
- [ ] Barra de paginação funcional (criar até `10`, renomear, reordenar, excluir com confirmação condicional, drag-and-drop entre páginas e sincronia com hardware)
- [ ] `cross-check.md` (se executado) sem CRITICAL nem HIGH
- [ ] `regression-watch.md` gerado

## 11. Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-27 | Versão inicial gerada por `/reversa-plan` | reversa |
