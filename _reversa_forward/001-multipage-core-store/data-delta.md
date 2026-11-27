# Data Delta: Modelo de Dados e Persistência Multipágina

> Identificador: `001-multipage-core-store`
> Data: `2026-11-27`

## 1. Alterações em Memória (`src-tauri/src/shared.rs`)

```rust
pub const MAX_PAGES: usize = 10;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Page {
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub name: Option<String>,
	pub keys: Vec<Option<ActionInstance>>,
	pub sliders: Vec<Option<ActionInstance>>,
	#[serde(default)]
	pub infobars: Vec<Option<ActionInstance>>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
	pub id: String,
	pub pages: Vec<Page>,
	#[serde(skip)]
	pub stale: bool,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Context {
	pub device: String,
	pub profile: String,
	#[serde(default)]
	pub page: u8,
	pub controller: String,
	pub position: u8,
}

#[derive(Clone, PartialEq, Eq, Hash, serde_with::SerializeDisplay, serde_with::DeserializeFromStr)]
pub struct ActionContext {
	pub device: String,
	pub profile: String,
	pub page: u8,
	pub controller: String,
	pub position: u8,
	pub index: u16,
}
```

- **Formato `Display` de `ActionContext`:** `"{device}.{profile}.{page}.{controller}.{position}.{index}"` (6 segmentos).
- **Formato `FromStr` de `ActionContext`:**
  - `>= 6` segmentos: `index = seg[len-1]`, `position = seg[len-2]`, `controller = seg[len-3]`, `page = seg[len-4]` (validado `< MAX_PAGES as u8`), `profile = seg[1..len-4].join(".")`, `device = seg[0]`.
  - `5` segmentos (legado): `page = 0`, `device = seg[0]`, `profile = seg[1]`, `controller = seg[2]`, `position = seg[3]`, `index = seg[4]`.

## 2. Alterações em Disco (`src-tauri/src/store/simplified_profile.rs`)

```rust
#[derive(Clone, serde_with::SerializeDisplay, serde_with::DeserializeFromStr)]
pub struct DiskActionContext {
	pub page: u8,
	pub controller: String,
	pub position: u8,
	pub index: u16,
}

#[derive(Serialize, Deserialize)]
pub struct DiskPage {
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub name: Option<String>,
	pub keys: Vec<Option<DiskActionInstance>>,
	pub sliders: Vec<Option<DiskActionInstance>>,
	#[serde(default)]
	pub infobars: Vec<Option<DiskActionInstance>>,
}

#[derive(Serialize, Deserialize)]
pub struct DiskProfile {
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub page_zero_name: Option<String>,
	pub keys: Vec<Option<DiskActionInstance>>,
	pub sliders: Vec<Option<DiskActionInstance>>,
	#[serde(default)]
	pub infobars: Vec<Option<DiskActionInstance>>,
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub pages: Vec<DiskPage>,
}
```

- **Formato `Display` de `DiskActionContext`:** `"{page}.{controller}.{position}.{index}"` (4 segmentos).
- **Formato `FromStr` de `DiskActionContext`:**
  - `4` ou `6` segmentos: extrai os últimos 4 (`page`, `controller`, `position`, `index`).
  - `3` ou `5` segmentos (legado): define `page = 0` e extrai os últimos 3 (`controller`, `position`, `index`).
- **Invariante de `DiskProfile`:**
  - `Profile.pages[0]` serializa em `keys`, `sliders`, `infobars` e `page_zero_name` na raiz.
  - `Profile.pages[1..]` serializa em `DiskProfile.pages` (máximo 9 entradas extras, totalizando 10 páginas).

## 3. Alterações de Estado do Dispositivo (`src-tauri/src/store/profiles.rs`)

```rust
#[derive(Serialize, Deserialize)]
pub struct DeviceConfig {
	pub selected_profile: String,
	#[serde(default, skip_serializing_if = "HashMap::is_empty")]
	pub selected_pages: HashMap<String, u8>,
}
```

- Métodos adicionados em `DeviceStores`:
  - `get_selected_page(&mut self, device: &str, profile_id: &str, page_count: usize) -> Result<u8, anyhow::Error>`: retorna `selected_pages.get(profile_id).copied().unwrap_or(0)` limitado a `(page_count.saturating_sub(1)) as u8`.
  - `set_selected_page(&mut self, device: &str, profile_id: &str, page: u8) -> Result<(), anyhow::Error>`: valida `page < MAX_PAGES as u8`, atualiza `selected_pages` e persiste `store.save()`.
  - Limpeza em `delete_profile` e migração de chave em `rename_profile` (com cópia quando `retain == true`).

## 4. Impacto para Sincronização Futura no Frontend (`003-multipage-frontend-ui`)

- `src/lib/Context.ts` receberá `page: number`.
- `src/lib/Profile.ts` receberá interface `Page` e mudará `keys`/`sliders`/`infobars` para `pages: Page[]`.
