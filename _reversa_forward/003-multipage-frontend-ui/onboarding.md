# Onboarding: Interface Visual e Sincronização Multipágina

> Identificador: `003-multipage-frontend-ui`
> Data: `2026-11-27`

## Como validar esta entrega

1. **Verificação estática de tipos e build do frontend:**
   ```bash
   deno task check
   deno task build
   ```
   Confirme zero erros de TypeScript/Svelte em `src/`.

2. **Roteiro de teste visual completo (`deno task tauri dev`):**
   - **Criar e renomear páginas:** Clique em `+` na barra abaixo da grade até ter 3 páginas; dê duplo clique na aba `2`, renomeie para `Áudio` e confirme exibição `2 · Áudio`.
   - **Confirmação inteligente de exclusão:** Crie uma página `4` vazia e exclua-a (deve remover sem diálogo); adicione uma ação na página `3` e clique em excluir (deve exibir diálogo de confirmação).
   - **Mover ação entre páginas:** Arraste uma tecla da página `1`, mantenha sobre a aba `2 · Áudio` por `350ms` (a visualização muda para a página `2`) e solte numa tecla vazia.
   - **Configurar *Ir para Página*:** Arraste a ação nativa *Go to Page* para uma tecla, selecione a página destino no painel inferior e dê duplo clique na tecla (ou pressione no hardware) para verificar o salto imediato.
   - **Inspeção de memória (DevTools):** Com 3 páginas populadas, abra `Inspect Element` e verifique em `<div bind:this={iframeContainer}>` que apenas os `<iframe>` da página visível existem no DOM.
