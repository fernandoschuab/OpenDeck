# Fluxograma: `frontend_ui` — Renderização `<canvas>` e Property Inspector

```mermaid
flowchart LR
    A[Key.svelte reativo a slot] --> B[CanvasLock.lock]
    B --> C[rendererHelper::renderImage]
    C --> D[Desenha bg, imagem, texto, OK/Alert, pressed]
    D --> E[setTimeout 10ms -> invoke update_image]
    E --> F[Rust valida selected_profile -> elgato::update_image]
```
