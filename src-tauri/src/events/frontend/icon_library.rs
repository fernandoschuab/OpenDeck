use super::Error;
use crate::shared::config_dir;
use crate::store::{NotProfile, Store};

use anyhow::{Context, ensure};
use roxmltree::{Document, ParsingOptions};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

const SVG_NAMESPACE: &str = "http://www.w3.org/2000/svg";
const MAX_SVG_BYTES: usize = 128 * 1024;
const MAX_LIBRARY_BYTES: usize = 8 * 1024 * 1024;
const MAX_IMPORT_FILES: usize = 64;
const MAX_COLLECTIONS: usize = 100;
const MAX_ICONS: usize = 1_000;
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
	ImportIcons { collection_id: String, icons: Vec<IconImport> },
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
			LibraryEdit::ImportIcons { collection_id, icons } => {
				ensure!(!icons.is_empty() && icons.len() <= MAX_IMPORT_FILES, "import_limit");
				let count = self.collections.iter().map(|collection| collection.icons.len()).sum::<usize>();
				let total_bytes = self.collections.iter().flat_map(|collection| &collection.icons).map(|icon| icon.svg.len()).sum::<usize>();
				let imported_bytes = icons.iter().map(|icon| icon.svg.len()).sum::<usize>();
				ensure!(count + icons.len() <= MAX_ICONS && total_bytes + imported_bytes <= MAX_LIBRARY_BYTES, "library_limit");
				let start_id = self.next_id;
				let next_id = start_id.checked_add(icons.len() as u64).context("library_limit")?;
				let new_icons = icons
					.into_iter()
					.enumerate()
					.map(|(index, icon)| {
						let name = name(&icon.name)?;
						validate_svg(&icon.svg).map_err(|error| anyhow::anyhow!("{error}: {name}"))?;
						Ok(Icon {
							id: (start_id + index as u64 + 1).to_string(),
							name,
							svg: icon.svg,
						})
					})
					.collect::<anyhow::Result<Vec<_>>>()?;
				self.collection(&collection_id)?.icons.extend(new_icons);
				self.next_id = next_id;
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
	fn import_is_atomic_and_ids_are_never_reused() {
		let mut library = IconLibrary::default();
		library.edit(LibraryEdit::CreateCollection { name: "Áudio".into() }).unwrap();
		assert!(library.edit(LibraryEdit::CreateCollection { name: " áUDIO ".into() }).is_err());
		let collection_id = library.collections[0].id.clone();

		assert!(
			library
				.edit(LibraryEdit::ImportIcons {
					collection_id: collection_id.clone(),
					icons: vec![import("Música", VALID), import("Inválido", "<html/>")]
				})
				.is_err()
		);
		assert_eq!(library.next_id, 1);
		assert!(library.collections[0].icons.is_empty());

		library
			.edit(LibraryEdit::ImportIcons {
				collection_id: collection_id.clone(),
				icons: vec![import("Música", VALID)],
			})
			.unwrap();
		let icon_id = library.collections[0].icons[0].id.clone();
		library
			.edit(LibraryEdit::RenameIcon {
				collection_id: collection_id.clone(),
				icon_id: icon_id.clone(),
				name: "Som".into(),
			})
			.unwrap();

		let timestamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
		let directory = std::env::temp_dir().join(format!("opendeck-icon-library-test-{}-{timestamp}", std::process::id()));
		std::fs::create_dir(&directory).unwrap();
		let store = Store::new("icon-library", &directory, library).unwrap();
		store.save().unwrap();
		let restored_store = Store::new("icon-library", &directory, IconLibrary::default()).unwrap();
		std::fs::remove_dir_all(&directory).unwrap();
		let mut restored = restored_store.value;
		assert_eq!(restored.collections[0].icons[0].name, "Som");
		assert_eq!(restored.collections[0].icons[0].svg, VALID);
		restored
			.edit(LibraryEdit::RemoveIcon {
				collection_id: collection_id.clone(),
				icon_id: icon_id.clone(),
			})
			.unwrap();
		restored
			.edit(LibraryEdit::ImportIcons {
				collection_id,
				icons: vec![import("Som", VALID)],
			})
			.unwrap();
		assert_ne!(restored.collections[0].icons[0].id, icon_id);
	}
}
