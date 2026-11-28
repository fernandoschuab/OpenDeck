# Pastas com várias páginas

## 1. Resumo executivo

Abrir uma pasta pela grade do Stream Deck e editar suas páginas no OpenDeck mantendo o perfil ativo.

## 2. Contexto a partir do legado

O agrupamento de perfis por barra permanece disponível. A feature estende armazenamento, navegação e editor descritos em `_reversa_sdd/domain.md#glossário-de-domínio` e nos adendos 001 a 003.

## 3. Personas e cenários de uso

Operador organiza controles de OBS, música ou aplicativos em pastas. Configura e testa a mesma tela pelo editor e pelo dispositivo.

## 4. Regras de negócio novas ou alteradas

Uma pasta tem de uma a dez páginas, um único nível e uma tecla de retorno em todas as páginas. Abre na primeira página. Retorna à página de origem. A troca de perfil volta à raiz do destino.

## 5. Requisitos Funcionais

- RF01 Criar, nomear, abrir e excluir pastas pelo editor. Remover atalho preserva conteúdo e permite vincular novamente.
- RF02 Criar, renomear, excluir e reordenar páginas da pasta. Página final protegida.
- RF03 Navegar na pasta por ações nativas e gestos já disponíveis no dispositivo.
- RF04 Manter isolamento de ações, imagens, configurações e eventos entre raiz e pastas.

## 6. Requisitos Não Funcionais

Preservar leitura de perfis antigos e identidade serializada das ações na raiz. Usar os mesmos locks do perfil.

## 7. Critérios de Aceitação

Duas pastas com mesmo plugin e tecla mantêm estados independentes após reordenação e reabertura. Voltar retorna ao ponto de entrada. Excluir última página falha. Imagem atrasada de outra localização não sobrescreve a tela ativa.

## 8. Prioridade MoSCoW

Obrigatório RF01–RF04. Pastas aninhadas ficam fora da primeira versão.

## 9. Esclarecimentos

Retorno ocupa uma posição fixa no teclado. Controles de página são configuráveis.

## 10. Lacunas

Validação em equipamento depende de disponibilidade de dispositivo físico.

## 11. Histórico de alterações

2026-11-28 — Requisitos iniciais.
