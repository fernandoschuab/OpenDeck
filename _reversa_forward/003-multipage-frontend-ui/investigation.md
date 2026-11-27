# Investigation: Interface Visual e Sincronização Multipágina

> Identificador: `003-multipage-frontend-ui`
> Data: `2026-11-27`

## 1. Pontos de acoplamento do formato `ActionContext` no Frontend

Inspeção completa de `src/` identificou todos os pontos que dependem da estrutura string de `ActionContext` ou dos vetores diretos de `Profile`:
1. `src/components/Key.svelte` (linha 33): `inslot.context.split(".")[0] != context.device` (continua `split[0]`, mas linha 118 monta string `${context.device}.${context.profile}.${context.controller}.${context.position}.0` → precisa incluir `${context.page}` via `formatActionContext(context, 0)`!).
2. `src/components/PropertyInspectorView.svelte` (linhas 23–54): `const split = instance.context.split(".")` onde `split[2]` era `controller`, `split[3]` era `position` e `split[4]` era `index`. Com `6` segmentos (ou perfis contendo caracteres especiais), `parseActionContext(instance.context)` extrai do fim (`index`, `position`, `controller`, `page`, `profile`, `device`) sem erro.
3. `src/components/PropertyInspectorView.svelte` (linhas 165–169): `profile.keys` / `profile.sliders` / `profile.infobars` mudam para `currentPage.keys` / `currentPage.sliders` / `currentPage.infobars` onde `currentPage = profile.pages[selectedPage] ?? profile.pages[0]`.
4. `src/components/ParentActionView.svelte` (linhas 24–88): todas as leituras/escritas em `profile.keys[$inspectedParentAction!.position]` mudam para `profile.pages[$inspectedParentAction!.page].keys[$inspectedParentAction!.position]`.
5. `src/components/DeviceView.svelte` (linhas 35–76 e 180–250): indexa `activePage = profile.pages[selectedPage] ?? profile.pages[0]` e inclui `page: selectedPage` em todos os objetos `Context` passados para `Key` e `invoke`.

## 2. Configuração nativa de `opendeck.gotopage`

- Ações de plugins usam `instance.action.property_inspector` (URL servida pelo `tiny_http` carregada num `<iframe>`).
- Já `opendeck.gotopage` é uma ação nativa interna (`plugin == "opendeck"`, `property_inspector == ""`). Quando `$inspectedInstance` é uma string cujo `instance.action.uuid == "opendeck.gotopage"`, `PropertyInspectorView.svelte` pode renderizar diretamente um bloco Svelte estilizado com Tailwind v4 contendo um `<select>` de `1` a `Math.max(profile.pages.length, 10)` (destacando páginas já existentes no perfil atual) e persistindo via `invoke("set_instance_settings", { context: instance.context, settings: { page: targetIndex } })`.

## 3. Sistema de traduções (`src/lib/i18n.ts`)

- `src/lib/i18n.ts` importa todos os JSONs em `translations/*.json` via `import.meta.glob` e usa `"en"` como `FALLBACK_LOCALE`. Se uma chave não existir em `translations/en.json`, `translate()` lança `throw new Error(...)` quebrando a renderização Svelte! Portanto, `translations/en.json` é requisito obrigatório na Fase 1 de Preparação.
