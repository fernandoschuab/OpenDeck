# Data Delta: Eventos, Comandos e Navegação Multipágina

> Identificador: `002-multipage-events-navigation`
> Data: `2026-11-27`

## 1. Catálogo de Ações Internas (`src-tauri/src/shared.rs`)

Três novas entradas em `CATEGORIES[PRODUCT_NAME].actions`:

| UUID | Nome padrão | `controllers` | `supported_in_multi_actions` | `settings` |
|------|-------------|---------------|------------------------------|------------|
| `opendeck.nextpage` | `"Next Page"` | `["Keypad", "Encoder"]` | `true` | `{}` |
| `opendeck.prevpage` | `"Previous Page"` | `["Keypad", "Encoder"]` | `true` | `{}` |
| `opendeck.gotopage` | `"Go to Page"` | `["Keypad", "Encoder"]` | `true` | `{ "page": 0 }` (`u8`, índice `0..9`) |

## 2. Payloads de Eventos Tauri e Inbound

### Evento Backend → Frontend (`"page_changed"`)
```rust
#[derive(Clone, serde::Serialize)]
pub struct PageChangedEvent {
	pub device: String,
	pub profile: String,
	pub page: u8,
}
```

### Evento Hardware/Plugin → Backend (`InboundEventType::TouchscreenSwipe`)
```rust
#[derive(Deserialize)]
pub struct TouchscreenSwipePayload {
	pub device: String,
	pub start: (u16, u16),
	pub end: (u16, u16),
}
```
