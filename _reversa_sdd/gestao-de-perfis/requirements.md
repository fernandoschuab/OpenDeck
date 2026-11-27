# Requirements: Gestão de Perfis e Persistência (`gestao-de-perfis`)

> Gerado por: `reversa-writer` | Data: `2026-11-27` | Confidência: 🟢 CONFIRMADO

## 1. Resumo
Gerencia criação, seleção, renomeação, exclusão e troca automática de perfis por dispositivo com persistência atômica e portabilidade entre hardware/SO (`src-tauri/src/store/`). 🟢

## 2. Requisitos Funcionais

| ID | Requisito | MoSCoW | Confidência |
|----|-----------|--------|-------------|
| RF-GP-01 | Armazenar perfis em `profiles/<device>/<id>.json` suportando agrupamento de 1 nível (`grupo/perfil`) | Must | 🟢 |
| RF-GP-02 | Gravar alterações atomicamente via `.json.temp` + `sync_data()` + `.json.bak` resolvendo symlinks | Must | 🟢 |
| RF-GP-03 | Omitir `device` e `profile` em `DiskActionContext` e extrair imagens `data:` para `images/` | Must | 🟢 |
| RF-GP-04 | Alternar perfil automaticamente a cada `1000ms` segundo janela ativa (`application_watcher.rs`) | Should | 🟢 |

## 3. Critérios de Aceitação

```gherkin
Cenário: Troca de perfil com proteção contra perda de alterações pendentes
  Dado um dispositivo com perfil A marcado como stale
  Quando o usuário seleciona o perfil B
  Então o sistema salva o perfil A imediatamente, envia willDisappear para A, limpa a tela e envia willAppear para B
```
