# Regressões — 008

| ID | Regra esperada | Verificação |
|---|---|---|
| W001 | Um arquivo recusado não impede a importação dos SVGs válidos. IDs removidos não voltam a ser usados. | Testes Rust com reabertura do Store. |
| W002 | A prévia mantém cor e fundo. Aplicar grava imagem só no estado selecionado. | Teste de interface com IPC simulado. |
| W003 | Excluir ícone ou coleção preserva a imagem já aplicada. | Teste de interface com IPC simulado. |
