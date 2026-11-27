# Interface: Schema JSON de Perfil e Contexto (`DiskProfile` / `ActionContext`)

> Identificador: `001-multipage-core-store`
> Tipo: Arquivo JSON em disco + Token string WebSocket
> Caminhos: `<config_dir>/profiles/<device>/<profile>.json` e `<config_dir>/profiles/<device>.json`

## 1. Formato `DiskProfile` (`<profile>.json`)

### Caso A: Perfil de 1 página (idêntico ao formato legado na raiz)
```json
{
  "keys": [
    {
      "action": { "...": "..." },
      "context": "0.Keypad.0.0",
      "states": [ { "...": "..." } ],
      "current_state": 0,
      "settings": {},
      "children": null
    },
    null
  ],
  "sliders": [],
  "infobars": []
}
```

### Caso B: Perfil multipágina (`2` a `10` páginas)
```json
{
  "page_zero_name": "Principal",
  "keys": [ null ],
  "sliders": [],
  "infobars": [],
  "pages": [
    {
      "name": "Áudio",
      "keys": [
        {
          "action": { "...": "..." },
          "context": "1.Keypad.0.0",
          "states": [ { "...": "..." } ],
          "current_state": 0,
          "settings": {},
          "children": null
        }
      ],
      "sliders": [],
      "infobars": []
    }
  ]
}
```

## 2. Regras de Compatibilidade e Erros

- **Leitura legada (`from_value`):**
  - `"pages"` ausente → `Profile.pages` terá tamanho `1` contendo a página da raiz.
  - `"context": "Keypad.0.0"` (3 segmentos) ou `"sd-00.Default.Keypad.0.0"` (5 segmentos) → desserializa com `page = 0`.
  - Mais de `9` entradas em `"pages"` (total > `10` páginas) → truncado em `MAX_PAGES` (`10`) com `log::warn!` para nunca acionar fallback destrutivo em `Store::new`.
- **Formato `DeviceConfig` (`<device>.json`):**
  ```json
  {
    "selected_profile": "Default",
    "selected_pages": {
      "Default": 1,
      "OBS": 0
    }
  }
  ```
- **Idempotência:** Ler e regravar qualquer perfil válido produz exatamente o mesmo número de páginas, estados e referências de imagem sem duplicar diretórios em `images/`.
