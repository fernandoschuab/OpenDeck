# ADR-002: Persistência JSON Atômica e Portátil (`Store<T>` + `DiskProfile`)

* **Status:** Aceito 🟢
* **Contexto:** Perfis precisam sobreviver a quedas de energia, suportar compartilhamento entre dispositivos via symlinks (`f10df5d`) e ser portáteis sem IDs de serial de hardware.
* **Decisão:** `Store::save` escreve em `.json.temp` com lock e `sync_data()`, faz backup `.json.bak` e realiza `rename` atômico; `DiskProfile`/`DiskActionContext` removem `device` e `profile` do JSON gravado em disco.
* **Alternativas consideradas:** Banco SQLite local (dificultaria edição manual, symlinks e backup simples de arquivos).
* **Consequências:** Alta portabilidade; exige atenção a mudanças de schema porque `Store::new` usa `default` se a desserialização falhar.
