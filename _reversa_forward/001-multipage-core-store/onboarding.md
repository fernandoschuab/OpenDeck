# Onboarding: Modelo de Dados e Persistência Multipágina

> Identificador: `001-multipage-core-store`
> Data: `2026-11-27`

## Como validar esta entrega

1. **Executar suíte de testes unitários do backend Rust:**
   ```bash
   cd src-tauri && cargo test
   ```
   Verifique a aprovação dos testes de:
   - Leitura de JSON legado de 1 página sem campo `pages` e sem prefixo de página em `DiskActionContext`.
   - Serialização de perfil de 1 página omitindo `"pages"` na raiz e perfil de 3 páginas gravando `"pages"` com 2 páginas extras (`1` e `2`).
   - Parse de `ActionContext` com 5 segmentos (legado → `page = 0`) e 6 segmentos (`page = 0..9`), rejeitando `page >= 10`.
   - Clamp automático de `DeviceStores::get_selected_page` quando o índice salvo em disco excede `pages.len() - 1`.

2. **Verificar compilação completa do crate Tauri:**
   ```bash
   cd src-tauri && cargo check
   ```
   Confirme zero erros de compilação em todos os módulos (`shared`, `store`, `events`).

3. **Inspeção de arquivo em disco (teste manual com perfil existente):**
   - Copie um perfil legado `<config_dir>/profiles/<device>/Default.json` para ambiente de teste.
   - Confirme que após inicialização do `ProfileStores` sem adição de páginas extras, o JSON salvo mantém `"keys"`, `"sliders"` e `"infobars"` na raiz e preserva imagens existentes em `images/<device>/Default/`.
