# Cores de ícone e fundo

## 1. Resumo executivo
Ajustar as cores de ícone e fundo de cada estado com um seletor comum.

## 2. Contexto a partir do legado
O editor salva ActionState no perfil. A prévia usa canvas conforme `_reversa_sdd/adrs/003-webview-canvas-rendering.md`. A faixa do encoder possui renderização adicional no host.

## 3. Personas e cenários de uso
Operador escolhe cores para estados da tecla ou roda conforme o perfil e a iluminação.

## 4. Regras de negócio novas ou alteradas
Ícone e fundo são independentes. Cor original remove a tinta. Transparente remove o fundo da arte. Aplicar persiste. Cancelar descarta o rascunho.

## 5. Requisitos Funcionais
- RF01 Paleta de famílias e tons, HLS e Hex sincronizados.
- RF02 Prévia de tinta sobre silhueta, com SVG ou imagem original preservada.
- RF03 Exibir o resultado na grade e no dispositivo. Na faixa, colorir o ícone principal quando o layout o define e aplicar o fundo por trás do layout.
- RF04 Ações antigas continuam carregando.

## 6. Requisitos Não Funcionais
Reusar fonte e máscara enquanto o usuário ajusta cor. Agrupar redesenhos por quadro e salvar uma vez por aplicação.

## 7. Critérios de Aceitação
Seletor opera por teclado, Hex parcial não é aplicado, cancelar não grava, aplicar afeta apenas o campo e estado escolhido.

## 8. Prioridade MoSCoW
RF01–RF04 obrigatórios. Catálogo de SVGs segue como feature separada.

## 9. Esclarecimentos
Seletores atuais de texto, traço e imagem sólida permanecem disponíveis.

## 10. Lacunas
Validação física do dispositivo depende de ensaio.

## 11. Histórico
2026-11-28 — Requisitos iniciais.
