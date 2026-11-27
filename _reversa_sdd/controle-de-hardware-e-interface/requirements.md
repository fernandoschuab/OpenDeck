# Requirements: Controle de Hardware e Interface (`controle-de-hardware-e-interface`)

> Gerado por: `reversa-writer` | Data: `2026-11-27` | Confidência: 🟢 CONFIRMADO

## 1. Resumo
Controla dispositivos USB HID Elgato (`elgato-streamdeck 0.14`), gerenciamento de repouso (`device_sleep`), renderização `<canvas>` das teclas/mostradores na WebView Svelte e exibição de Property Inspectors. 🟢

## 2. Requisitos Funcionais

| ID | Requisito | MoSCoW | Confidência |
|----|-----------|--------|-------------|
| RF-HW-01 | Descobrir dispositivos Elgato a cada `10s`, ler entradas HID e enviar imagens por tipo de controlador | Must | 🟢 |
| RF-HW-02 | Renderizar estados em `<canvas>` (`Key.svelte` + `rendererHelper.ts`) respeitando `image_override` e `text_override` | Must | 🟢 |
| RF-HW-03 | Descartar `update_image` quando `context.profile != selected_profile` | Must | 🟢 |
| RF-HW-04 | Gerenciar repouso por inatividade ou bloqueio de sessão descartando o primeiro toque que acorda o dispositivo | Should | 🟢 |

## 3. Critérios de Aceitação

```gherkin
Cenário: Proteção contra imagem obsoleta após troca de perfil
  Dado o dispositivo exibindo o perfil "OBS"
  Quando uma renderização atrasada envia update_image com context do perfil "Default"
  Então o backend descarta a escrita evitando sobrescrever o visor do perfil "OBS"
```
