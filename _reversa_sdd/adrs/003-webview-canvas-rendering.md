# ADR-003: Renderização de Teclas via `<canvas>` no Frontend WebView

* **Status:** Aceito 🟢
* **Contexto:** Teclas precisam suportar fontes customizadas, SVG/GIF/PNG/WebP, alinhamento de texto, contorno e estado pressionado de forma idêntica na UI e no hardware.
* **Decisão:** `Key.svelte` + `rendererHelper.ts` compõem cada tecla em `<canvas>` HTML5 e enviam `toDataURL("image/jpeg")` via `invoke("update_image")` para o backend gravar no hardware (`elgato.rs`).
* **Alternativas consideradas:** Renderizar todo texto e SVG em Rust (duplicaria lógica entre UI e hardware e exigiria motor de fontes/SVG pesado).
* **Consequências:** Fidelidade visual 1:1 entre janela e hardware, porém exige que a WebView `"main"` permaneça viva em segundo plano e receba eventos quando o estado/perfil mudar pelo hardware.
