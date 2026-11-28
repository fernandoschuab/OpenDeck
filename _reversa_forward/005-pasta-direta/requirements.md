# Pasta direto na grade

## 1. Resumo executivo
Arrastar Folder para a grade cria uma pasta multipágina, com acesso imediato pela tecla.

## 2. Contexto a partir do legado
O adendo `_reversa_sdd/addenda/004-pastas-multipagina.md` registra IDs de pasta e página, ações e um gerenciador independente.

## 3. Personas e cenários de uso
Operador organiza teclas por tarefa, ajusta nome e páginas, duplica conteúdo quando precisa de uma variação e remove a pasta pela grade.

## 4. Regras de negócio novas ou alteradas
Tecla nova possui pasta própria. A remoção da última referência exclui a pasta. Pastas legadas compartilhadas permanecem até a última remoção. Pastas sem referência aparecem no gerenciador.

## 5. Requisitos Funcionais
- RF01 A ação aparece como Folder/Pasta. Soltar ou colar da lista em tecla raiz livre cria a pasta com uma página e ID inédito.
- RF02 Mover a tecla preserva ID. Copiar duplica páginas, ações, configurações e imagens em um novo ID.
- RF03 Remover tecla requer confirmação se for excluir pasta que contém ações. Remover página da raiz lista as pastas que perderão a última referência.
- RF04 O inspetor permite renomear e abrir. IDs e chaves persistidas da versão anterior permanecem legíveis.

## 6. Requisitos Não Funcionais
Salvar o slot e o catálogo juntos. Limpar imagens da pasta após persistência confirmada.

## 7. Critérios de Aceitação
Criar duas pastas com o mesmo nome, navegar e copiar dados com independência, mover sem perda, cancelar remoção, confirmar remoção e preservar referências antigas.

## 8. Prioridade MoSCoW
RF01 a RF04 obrigatórios. O escopo continua limitado a um nível dentro do perfil.

## 9. Esclarecimentos
Cópia e movimentação entre teclas seguem o escopo atual de pasta dentro do mesmo perfil e dispositivo.

## 10. Lacunas
Testes físicos dependem de hardware.

## 11. Histórico de alterações
2026-11-28 — Requisitos iniciais.
