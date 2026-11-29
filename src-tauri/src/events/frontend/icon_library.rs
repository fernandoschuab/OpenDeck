use super::Error;
use crate::shared::config_dir;
use crate::store::{NotProfile, Store};

use anyhow::{Context, ensure};
use roxmltree::{Document, ParsingOptions};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

const SVG_NAMESPACE: &str = "http://www.w3.org/2000/svg";
const MAX_SVG_BYTES: usize = 128 * 1024;
const MAX_COLLECTIONS: usize = 100;
static LIBRARY_LOCK: Mutex<()> = Mutex::new(());

#[derive(Default, Serialize, Deserialize)]
pub struct IconLibrary {
	next_id: u64,
	collections: Vec<Collection>,
}

impl NotProfile for IconLibrary {}

#[derive(Serialize, Deserialize)]
struct Collection {
	id: String,
	name: String,
	icons: Vec<Icon>,
}

#[derive(Serialize, Deserialize)]
struct Icon {
	id: String,
	name: String,
	svg: String,
}

#[derive(Deserialize)]
pub struct IconImport {
	name: String,
	svg: String,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum LibraryEdit {
	CreateCollection { name: String },
	RenameCollection { collection_id: String, name: String },
	RemoveCollection { collection_id: String },
	RenameIcon { collection_id: String, icon_id: String, name: String },
	RemoveIcon { collection_id: String, icon_id: String },
}

fn name(value: &str) -> anyhow::Result<String> {
	let value = value.trim();
	ensure!(!value.is_empty() && value.chars().count() <= 100 && !value.chars().any(char::is_control), "invalid_name");
	Ok(value.to_owned())
}

fn validate_svg(svg: &str) -> anyhow::Result<()> {
	ensure!(svg.len() <= MAX_SVG_BYTES, "too_large");
	let options = ParsingOptions {
		nodes_limit: 16_384,
		..Default::default()
	};
	let document = Document::parse_with_options(svg.trim_start_matches('\u{feff}'), options).context("invalid_svg")?;
	let root = document.root_element();
	ensure!(root.has_tag_name((SVG_NAMESPACE, "svg")), "invalid_svg");
	for node in document.descendants() {
		ensure!(!node.is_pi(), "unsupported_svg");
		if !node.is_element() {
			continue;
		}
		let tag = node.tag_name().name();
		ensure!(!tag.eq_ignore_ascii_case("script") && !tag.eq_ignore_ascii_case("foreignObject"), "unsupported_svg");
		for attr in node.attributes() {
			ensure!(
				!attr.name().to_ascii_lowercase().starts_with("on") && (attr.name() != "href" || attr.value().trim().starts_with('#')),
				"unsupported_svg"
			);
		}
	}
	Ok(())
}

impl IconLibrary {
	fn collection(&mut self, id: &str) -> anyhow::Result<&mut Collection> {
		self.collections.iter_mut().find(|collection| collection.id == id).context("missing_collection")
	}

	fn collection_name(&self, input: &str, current_id: Option<&str>) -> anyhow::Result<String> {
		let name = name(input)?;
		let normalized = name.to_lowercase();
		ensure!(
			!self
				.collections
				.iter()
				.any(|collection| Some(collection.id.as_str()) != current_id && collection.name.to_lowercase() == normalized),
			"duplicate_collection"
		);
		Ok(name)
	}

	fn import(&mut self, collection_id: Option<String>, default_name: &str, icons: Vec<IconImport>) -> anyhow::Result<ImportResult> {
		let mut collection_id = match collection_id {
			Some(id) => Some(self.collection(&id)?.id.clone()),
			None => self.collections.iter().find(|item| item.name.eq_ignore_ascii_case(default_name)).map(|item| item.id.clone()),
		};
		let mut imported = 0;
		let mut rejected = Vec::new();
		for (index, icon) in icons.into_iter().enumerate() {
			let name = match name(&icon.name).and_then(|name| validate_svg(&icon.svg).map(|()| name)) {
				Ok(name) => name,
				Err(error) => {
					rejected.push(RejectedIcon { index, reason: error.to_string() });
					continue;
				}
			};
			if collection_id.is_none() {
				self.edit(LibraryEdit::CreateCollection { name: default_name.to_owned() })?;
				collection_id = self.collections.last().map(|item| item.id.clone());
			}
			self.next_id = self.next_id.checked_add(1).context("library_limit")?;
			let id = self.next_id.to_string();
			self.collection(collection_id.as_deref().context("missing_collection")?)?.icons.push(Icon { id, name, svg: icon.svg });
			imported += 1;
		}
		Ok(ImportResult { collection_id, imported, rejected })
	}

	fn edit(&mut self, edit: LibraryEdit) -> anyhow::Result<()> {
		match edit {
			LibraryEdit::CreateCollection { name: input } => {
				ensure!(self.collections.len() < MAX_COLLECTIONS, "library_limit");
				let name = self.collection_name(&input, None)?;
				self.next_id = self.next_id.checked_add(1).context("library_limit")?;
				self.collections.push(Collection {
					id: self.next_id.to_string(),
					name,
					icons: Vec::new(),
				});
			}
			LibraryEdit::RenameCollection { collection_id, name: input } => {
				let name = self.collection_name(&input, Some(&collection_id))?;
				self.collection(&collection_id)?.name = name;
			}
			LibraryEdit::RemoveCollection { collection_id } => {
				let index = self.collections.iter().position(|collection| collection.id == collection_id).context("missing_collection")?;
				self.collections.remove(index);
			}
			LibraryEdit::RenameIcon { collection_id, icon_id, name: input } => {
				self.collection(&collection_id)?.icons.iter_mut().find(|icon| icon.id == icon_id).context("missing_icon")?.name = name(&input)?;
			}
			LibraryEdit::RemoveIcon { collection_id, icon_id } => {
				let icons = &mut self.collection(&collection_id)?.icons;
				let index = icons.iter().position(|icon| icon.id == icon_id).context("missing_icon")?;
				icons.remove(index);
			}
		}
		Ok(())
	}
}

fn access_library(edit: Option<LibraryEdit>) -> anyhow::Result<IconLibrary> {
	let _guard = LIBRARY_LOCK.lock().map_err(|_| anyhow::anyhow!("library_unavailable"))?;
	let mut store = Store::new("icon-library", &config_dir(), IconLibrary::default())?;
	if let Some(edit) = edit {
		store.value.edit(edit)?;
		store.save()?;
	}
	Ok(store.value)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
	collection_id: Option<String>,
	imported: usize,
	rejected: Vec<RejectedIcon>,
}

#[derive(Serialize)]
struct RejectedIcon {
	index: usize,
	reason: String,
}

#[tauri::command]
pub async fn import_icon_files(collection_id: Option<String>, default_name: String, icons: Vec<IconImport>) -> Result<ImportResult, Error> {
	Ok(tokio::task::spawn_blocking(move || -> anyhow::Result<ImportResult> {
		let _guard = LIBRARY_LOCK.lock().map_err(|_| anyhow::anyhow!("library_unavailable"))?;
		let mut store = Store::new("icon-library", &config_dir(), IconLibrary::default())?;
		let result = store.value.import(collection_id, &default_name, icons)?;
		if result.imported > 0 {
			store.save()?;
		}
		Ok(result)
	})
	.await
	.context("library_unavailable")??)
}

#[tauri::command]
pub async fn get_icon_library() -> Result<IconLibrary, Error> {
	Ok(tokio::task::spawn_blocking(|| access_library(None)).await.context("library_unavailable")??)
}

#[tauri::command]
pub async fn edit_icon_library(edit: LibraryEdit) -> Result<IconLibrary, Error> {
	Ok(tokio::task::spawn_blocking(|| access_library(Some(edit))).await.context("library_unavailable")??)
}

#[cfg(test)]
mod tests {
	use super::*;

	const VALID: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><defs><path id="part" d="M10 10h4v4h-4z"/></defs><use href="#part"/></svg>"##;

	fn import(name: &str, svg: &str) -> IconImport {
		IconImport {
			name: name.to_owned(),
			svg: svg.to_owned(),
		}
	}

	#[test]
	fn validates_standalone_svg_and_preserves_internal_references() {
		assert!(validate_svg(VALID).is_ok());
		assert!(validate_svg("<html/>").is_err());
		assert!(validate_svg(&VALID.replace("href=\"#part\"", "href=\"other.svg#part\"")).is_err());
		assert!(validate_svg(&VALID.replace("</svg>", "<foreignObject/></svg>")).is_err());
		assert!(validate_svg(&VALID.replace("<use ", "<use onload=\"alert(1)\" ")).is_err());
		assert!(validate_svg(&format!("{}{}", " ".repeat(MAX_SVG_BYTES), VALID)).is_err());
	}

	#[test]
	fn large_import_keeps_valid_files_and_persists_unique_ids() {
		let mut library = IconLibrary::default();
		let invalid = library.import(None, "Importados", vec![import("Inválido", "<html/>")]).unwrap();
		assert_eq!(invalid.imported, 0);
		assert_eq!(invalid.rejected[0].reason, "invalid_svg");
		assert!(library.collections.is_empty());

		let mut pack = (0..1200).map(|index| import(&format!("Ícone {index}"), VALID)).collect::<Vec<_>>();
		pack.insert(70, import("Inválido", "<html/>"));
		let result = library.import(None, "Importados", pack).unwrap();
		assert_eq!(result.imported, 1200);
		assert_eq!(result.rejected[0].index, 70);
		assert!(library.edit(LibraryEdit::CreateCollection { name: " importados ".into() }).is_err());
		let collection_id = result.collection_id.unwrap();
		let icon_id = library.collections[0].icons[0].id.clone();
		let timestamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
		let directory = std::env::temp_dir().join(format!("opendeck-icon-library-test-{}-{timestamp}", std::process::id()));
		std::fs::create_dir(&directory).unwrap();
		Store::new("icon-library", &directory, library).unwrap().save().unwrap();
		let mut restored = Store::new("icon-library", &directory, IconLibrary::default()).unwrap().value;
		std::fs::remove_dir_all(&directory).unwrap();
		assert_eq!(restored.collections[0].icons.len(), 1200);
		assert_eq!(restored.collections[0].icons[0].svg, VALID);
		restored
			.edit(LibraryEdit::RemoveIcon {
				collection_id: collection_id.clone(),
				icon_id: icon_id.clone(),
			})
			.unwrap();
		restored.import(Some(collection_id), "Importados", vec![import("Novo", VALID)]).unwrap();
		assert!(!restored.collections[0].icons.iter().any(|icon| icon.id == icon_id));
	}
}
