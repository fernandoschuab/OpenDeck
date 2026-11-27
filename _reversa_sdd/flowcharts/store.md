# Fluxograma: Módulo `store` (`Store::new` & `Store::save`)

```mermaid
flowchart TD
    A[Store::new id, dir, default] --> B{id.json válido?}
    B -- Sim --> C[Remove .temp e .bak -> Retorna value]
    B -- Não --> D{id.json.temp válido?}
    D -- Sim --> E[Renomeia .temp -> id.json -> Retorna value]
    D -- Não --> F{id.json.bak válido?}
    F -- Sim --> G[Renomeia .bak -> id.json -> Retorna value]
    F -- Não --> H[Retorna default em memória]
```
