# Regressões — 007

| ID | Origem | Regra esperada | Verificação | Sinal de violação |
|---|---|---|---|---|
| W001 | `_reversa_sdd/domain.md#2-regras-de-negócio-confirmadas-e-inferidas` | Ícone e fundo são independentes por estado. Cancelar mantém o perfil. Aplicar persiste o alvo escolhido. | teste de interface | A prévia grava no perfil, afeta outro campo ou altera outro estado. |
| W002 | `_reversa_sdd/architecture.md#2-diagramas-c4-e-modelo-de-dados` | Estado legado carrega sem `icon_colour`. Remover a cor mantém a fonte da imagem. | teste Rust e teste de interface | Perfil legado muda de aparência ou perde o SVG original. |
| W003 | `_reversa_sdd/architecture.md#3-integrações-externas` | Fundo da faixa ocupa a camada inferior e preserva elementos opacos. O ícone principal aceita PNG com alfa. | teste Rust e IPC simulado | Fundo sobrepõe texto ou ícones, ou o ícone colorido perde a transparência. |
