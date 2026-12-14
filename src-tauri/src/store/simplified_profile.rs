//! Duplicates of many structs to facilitate saving profiles to disk in a format that can be transferred between devices or systems.

use crate::shared::{Action, ActionContext, ActionInstance, ActionState, Folder, MAX_PAGES, Page, PageAddress, Profile};

use std::{
	fs,
	path::{Path, PathBuf},
};

use path_slash::{PathBufExt, PathExt};
use serde::{Deserialize, Serialize};

#[derive(Clone, serde_with::SerializeDisplay, serde_with::DeserializeFromStr)]
pub struct DiskActionContext {
	pub page: u32,
	pub folder: Option<u32>,
	pub controller: String,
	pub position: u8,
	pub index: u16,
}

impl std::fmt::Display for DiskActionContext {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}.{}.{}.{}", PageAddress { folder: self.folder, page: self.page }, self.controller, self.position, self.index)
	}
}

impl std::str::FromStr for DiskActionContext {
	type Err = anyhow::Error;
	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let segments: Vec<&str> = s.split('.').collect();
		let len = segments.len();
		if len < 3 {
			anyhow::bail!("not enough context segments");
		}
		let index = u16::from_str(segments[len - 1])?;
		let position = u8::from_str(segments[len - 2])?;
		let controller = segments[len - 3].to_owned();
		let address = if len == 4 || len >= 6 {
			let token = segments[len - 4];
			if token.starts_with('f') {
				token.parse()?
			} else {
				PageAddress {
					folder: None,
					page: u32::from(token.parse::<u8>()?),
				}
			}
		} else {
			PageAddress::default()
		};
		Ok(Self {
			page: address.page,
			folder: address.folder,
			controller,
			position,
			index,
		})
	}
}

impl From<ActionContext> for DiskActionContext {
	fn from(value: ActionContext) -> Self {
		Self {
			page: value.page,
			folder: value.folder,
			controller: value.controller,
			position: value.position,
			index: value.index,
		}
	}
}

impl DiskActionContext {
	fn into_action_context(self, device: String, profile: String) -> ActionContext {
		ActionContext {
			device,
			profile,
			page: self.page,
			folder: self.folder,
			controller: self.controller,
			position: self.position,
			index: self.index,
		}
	}
}

/// Get the file extension for a data URL from its MIME subtype, e.g. `png` for `data:image/png;base64,...` and `svg` for `data:image/svg+xml,...`.
fn data_url_extension(url: &str) -> Option<&str> {
	let (_, subtype) = url.strip_prefix("data:")?.split_once(',')?.0.split_once('/')?;
	subtype.split([';', '+']).next().filter(|extension| !extension.is_empty())
}

#[derive(Serialize, Deserialize)]
pub struct DiskActionInstance {
	pub action: Action,
	pub context: DiskActionContext,
	pub states: Vec<ActionState>,
	pub current_state: u16,
	pub settings: serde_json::Value,
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	pub close_app_on_hold: bool,
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	pub show_app_running: bool,
	pub children: Option<Vec<DiskActionInstance>>,
}

impl DiskActionInstance {
	fn from_instance(mut value: ActionInstance, config_dir: &Path) -> Self {
		let disk_context: DiskActionContext = value.context.clone().into();
		let image_dir = config_dir.join("images").join(&value.context.device).join(&value.context.profile).join(disk_context.to_string());

		let normalise_path = |value: &str| -> String {
			let path = Path::new(value);
			if path.starts_with(&image_dir) {
				path.strip_prefix(&image_dir).unwrap().to_slash_lossy().into_owned()
			} else if path.starts_with(config_dir) {
				path.strip_prefix(config_dir).unwrap().to_slash_lossy().into_owned()
			} else {
				path.to_slash_lossy().into_owned()
			}
		};

		let normalise_image = |index: usize, image: &mut String, suffix: &str| {
			if image.trim() == "data:" {
				*image = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVQIW2NgYGD4DwABBAEAwS2OUAAAAABJRU5ErkJggg==".to_owned();
			}

			if let Some(extension) = data_url_extension(image) {
				let data = if image.contains(";base64,") {
					use base64::Engine;
					let Ok(data) = base64::engine::general_purpose::STANDARD.decode(image.split_once(";base64,").unwrap().1) else {
						return;
					};
					data
				} else {
					image.split_once(',').unwrap().1.as_bytes().to_vec()
				};

				let filename = format!("{}{}.{}", index, suffix, extension);
				if fs::create_dir_all(&image_dir).is_err() || fs::write(image_dir.join(&filename), data).is_err() {
					return;
				};
				*image = filename;
			}

			*image = normalise_path(image);
		};

		for (index, state) in value.states.iter_mut().enumerate() {
			if state.text_override.as_ref().map(|s| s.is_empty()).unwrap_or(false) {
				state.text_override = None;
			}

			if let Some(ref mut image) = state.image_override {
				normalise_image(index, image, "-user");
			}
			normalise_image(index, &mut state.image, "");
		}
		for state in value.action.states.iter_mut() {
			state.image = normalise_path(&state.image);
		}
		value.action.icon = normalise_path(&value.action.icon);
		value.action.property_inspector = normalise_path(&value.action.property_inspector);

		Self {
			context: disk_context,
			action: value.action,
			states: value.states,
			current_state: value.current_state,
			settings: value.settings,
			close_app_on_hold: value.close_app_on_hold,
			show_app_running: value.show_app_running,
			children: value.children.map(|c| c.into_iter().map(|v| Self::from_instance(v, config_dir)).collect()),
		}
	}
}

impl DiskActionInstance {
	fn into_action_instance(self, path: &Path, config_dir: &Path) -> ActionInstance {
		let mut iter = path.strip_prefix(config_dir).unwrap().iter();
		let device = iter.nth(1).unwrap().to_string_lossy().into_owned();
		let mut profile = iter.map(|x| x.to_string_lossy()).collect::<Vec<_>>().join("/");
		profile = profile[..profile.len() - 5].to_owned();

		let reconstruct_path = |value: &str| -> String {
			if !(value.is_empty() || value.starts_with("data:") || value.starts_with("opendeck/")) {
				config_dir.join(PathBuf::from_slash(value)).to_string_lossy().into_owned()
			} else {
				value.to_owned()
			}
		};

		let reconstruct_image = |image: &mut String| {
			if let Some(true) = image.chars().next().map(|v| v.is_numeric()) {
				let page_dir = config_dir.join("images").join(&device).join(&profile).join(self.context.to_string());
				let candidate = page_dir.join(&image);
				if !candidate.exists() && self.context.folder.is_none() && self.context.page == 0 {
					let legacy_dir = config_dir
						.join("images")
						.join(&device)
						.join(&profile)
						.join(format!("{}.{}.{}", self.context.controller, self.context.position, self.context.index));
					let legacy_candidate = legacy_dir.join(&image);
					if legacy_candidate.exists() {
						*image = legacy_candidate.to_string_lossy().into_owned();
						return;
					}
				}
				*image = candidate.to_string_lossy().into_owned();
			} else {
				*image = reconstruct_path(image);
			}
		};

		let mut states = self.states.clone();
		for state in states.iter_mut() {
			if let Some(ref mut image) = state.image_override {
				reconstruct_image(image);
			}
			reconstruct_image(&mut state.image);
		}
		let mut action = self.action.clone();
		for state in action.states.iter_mut() {
			state.image = reconstruct_path(&state.image);
		}
		action.icon = reconstruct_path(&action.icon);
		action.property_inspector = reconstruct_path(&action.property_inspector);

		ActionInstance {
			context: self.context.into_action_context(device, profile),
			action,
			states,
			current_state: self.current_state,
			settings: self.settings,
			close_app_on_hold: self.close_app_on_hold,
			show_app_running: self.show_app_running,
			children: self.children.map(|c| c.into_iter().map(|v| v.into_action_instance(path, config_dir)).collect()),
		}
	}
}

#[derive(Serialize, Deserialize)]
pub struct DiskPage {
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub id: Option<u32>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub name: Option<String>,
	pub keys: Vec<Option<DiskActionInstance>>,
	pub sliders: Vec<Option<DiskActionInstance>>,
	#[serde(default)]
	pub infobars: Vec<Option<DiskActionInstance>>,
}

#[derive(Serialize, Deserialize)]
pub struct DiskFolder {
	pub name: String,
	pub pages: Vec<DiskPage>,
	pub next_page_id: u32,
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
	#[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
	pub folders: std::collections::BTreeMap<u32, DiskFolder>,
	#[serde(default, skip_serializing_if = "is_zero")]
	pub next_folder_id: u32,
}

fn is_zero(value: &u32) -> bool {
	*value == 0
}

fn page_to_disk(page: &Page, config_dir: &Path) -> DiskPage {
	DiskPage {
		id: page.id,
		name: page.name.clone(),
		keys: page.keys.clone().into_iter().map(|x| x.map(|v| DiskActionInstance::from_instance(v, config_dir))).collect(),
		sliders: page.sliders.clone().into_iter().map(|x| x.map(|v| DiskActionInstance::from_instance(v, config_dir))).collect(),
		infobars: page.infobars.clone().into_iter().map(|x| x.map(|v| DiskActionInstance::from_instance(v, config_dir))).collect(),
	}
}

fn page_from_disk(
	id: Option<u32>,
	name: Option<String>,
	keys: Vec<Option<DiskActionInstance>>,
	sliders: Vec<Option<DiskActionInstance>>,
	infobars: Vec<Option<DiskActionInstance>>,
	path: &Path,
	config_dir: &Path,
) -> Page {
	Page {
		id,
		name,
		keys: keys.into_iter().map(|x| x.map(|v| v.into_action_instance(path, config_dir))).collect(),
		sliders: sliders.into_iter().map(|x| x.map(|v| v.into_action_instance(path, config_dir))).collect(),
		infobars: infobars.into_iter().map(|x| x.map(|v| v.into_action_instance(path, config_dir))).collect(),
	}
}

impl DiskProfile {
	fn from_profile(value: &Profile, config_dir: &Path) -> Self {
		let first = value.pages.first().cloned().unwrap_or_default();
		let first_disk = page_to_disk(&first, config_dir);
		let extra_pages = value.pages.iter().skip(1).take(MAX_PAGES.saturating_sub(1)).map(|page| page_to_disk(page, config_dir)).collect();
		Self {
			page_zero_name: first_disk.name,
			keys: first_disk.keys,
			sliders: first_disk.sliders,
			infobars: first_disk.infobars,
			pages: extra_pages,
			folders: value
				.folders
				.iter()
				.map(|(&id, folder)| {
					(
						id,
						DiskFolder {
							name: folder.name.clone(),
							pages: folder.pages.iter().map(|page| page_to_disk(page, config_dir)).collect(),
							next_page_id: folder.next_page_id,
						},
					)
				})
				.collect(),
			next_folder_id: value.next_folder_id,
		}
	}
}

impl DiskProfile {
	fn into_profile(self, path: &Path, config_dir: &Path) -> Profile {
		let mut iter = path.strip_prefix(config_dir).unwrap().iter();
		let _ = iter.nth(1);
		let mut id = iter.map(|x| x.to_string_lossy()).collect::<Vec<_>>().join("/");
		id = id[..id.len() - 5].to_owned();

		let mut pages = vec![page_from_disk(None, self.page_zero_name, self.keys, self.sliders, self.infobars, path, config_dir)];
		if self.pages.len() >= MAX_PAGES {
			log::warn!("Profile {} exceeds MAX_PAGES ({}); truncating extra pages", id, MAX_PAGES);
		}
		for extra in self.pages.into_iter().take(MAX_PAGES.saturating_sub(1)) {
			pages.push(page_from_disk(None, extra.name, extra.keys, extra.sliders, extra.infobars, path, config_dir));
		}

		Profile {
			id,
			pages,
			folders: self
				.folders
				.into_iter()
				.map(|(id, folder)| {
					(
						id,
						Folder {
							name: folder.name,
							next_page_id: folder.next_page_id,
							pages: folder
								.pages
								.into_iter()
								.map(|page| page_from_disk(page.id, page.name, page.keys, page.sliders, page.infobars, path, config_dir))
								.collect(),
						},
					)
				})
				.collect(),
			next_folder_id: self.next_folder_id,
			stale: false,
		}
	}
}

impl super::FromAndIntoDiskValue for Profile {
	fn into_value(&self) -> Result<serde_json::Value, serde_json::Error> {
		let disk = DiskProfile::from_profile(self, &crate::shared::config_dir());
		serde_json::to_value(disk)
	}
	fn from_value(value: serde_json::Value, path: &Path) -> Result<Profile, serde_json::Error> {
		let disk: DiskProfile = serde_json::from_value(value)?;
		Ok(disk.into_profile(path, &crate::shared::config_dir()))
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::str::FromStr;

	#[test]
	fn disk_action_context_parses_legacy_and_new_formats() {
		let legacy_3 = DiskActionContext::from_str("Keypad.4.0").unwrap();
		assert_eq!(legacy_3.page, 0);
		assert_eq!(legacy_3.controller, "Keypad");
		assert_eq!(legacy_3.position, 4);
		assert_eq!(legacy_3.index, 0);

		let legacy_5 = DiskActionContext::from_str("sd-123.Default.Encoder.1.0").unwrap();
		assert_eq!(legacy_5.page, 0);
		assert_eq!(legacy_5.controller, "Encoder");

		let new_4 = DiskActionContext::from_str("2.Keypad.5.1").unwrap();
		assert_eq!(new_4.page, 2);
		assert_eq!(new_4.controller, "Keypad");
		assert_eq!(new_4.position, 5);
		assert_eq!(new_4.index, 1);
		assert_eq!(new_4.to_string(), "2.Keypad.5.1");
	}

	#[test]
	fn folder_profile_round_trip_keeps_page_and_action_identity() {
		let address = |folder, page| format!("f{folder}-{page}.Keypad.2.0");
		let value = |folder, page| {
			serde_json::json!({
				"id": page,
				"keys": [null, null, {
					"context": address(folder, page),
					"action": {"name": "Test", "uuid": "test.action", "plugin": "test.plugin", "states": []},
					"states": [{"image": "0.png"}],
					"current_state": 0,
					"settings": { "label": format!("{folder}/{page}") },
					"children": null,
				}],
				"sliders": []
			})
		};
		let raw = serde_json::json!({
			"keys": [], "sliders": [],
			"folders": {
				"0": {"name": "Music", "next_page_id": 99, "pages": [value(0, 98), value(0, 0)]},
				"1": {"name": "OBS", "next_page_id": 1, "pages": [value(1, 0)]},
			},
			"next_folder_id": 2,
		});
		let config_dir = Path::new("test-config");
		let profile_path = config_dir.join("profiles/sd-folder-test/Work.Main.json");
		let parse = |raw| serde_json::from_value::<DiskProfile>(raw).unwrap().into_profile(&profile_path, config_dir);
		let mut profile = parse(raw);
		let music = profile.address_at(Some(0), 1).unwrap();
		let obs = profile.address_at(Some(1), 0).unwrap();
		assert_ne!(music, obs);
		let music_context = profile.page_at(music).unwrap().keys[2].as_ref().unwrap().context.clone();
		assert_eq!(music_context.to_string().parse::<ActionContext>().unwrap(), music_context);

		profile.folders.get_mut(&0).unwrap().pages.swap(0, 1);
		profile.folders.get_mut(&0).unwrap().name = "Audio".to_owned();
		let reloaded = parse(serde_json::to_value(DiskProfile::from_profile(&profile, Path::new("test-config"))).unwrap());
		assert_eq!(reloaded.folders[&0].name, "Audio");
		assert_eq!(reloaded.address_at(Some(0), 0), Some(music));
		let music = reloaded.page_at(music).unwrap().keys[2].as_ref().unwrap();
		let obs = reloaded.page_at(obs).unwrap().keys[2].as_ref().unwrap();
		assert_eq!(music.context, music_context);
		assert_eq!(music.settings["label"], "0/0");
		assert_eq!(obs.settings["label"], "1/0");
		assert!(music.states[0].image.contains("f0-0.Keypad.2.0"));
		assert!(obs.states[0].image.contains("f1-0.Keypad.2.0"));
	}

	#[test]
	fn disk_profile_omits_pages_key_for_single_page() {
		let profile = Profile {
			id: "Default".to_owned(),
			pages: vec![Page::default()],
			..Default::default()
		};
		let val = serde_json::to_value(DiskProfile::from_profile(&profile, Path::new("test-config"))).unwrap();
		assert!(val.get("keys").is_some());
		assert!(val.get("sliders").is_some());
		assert!(val.get("pages").is_none());
		assert!(val.get("folders").is_none());
		assert!(val.get("next_folder_id").is_none());
	}

	#[test]
	fn disk_profile_serializes_extra_pages_and_caps_at_max() {
		let pages = (0..12)
			.map(|i| Page {
				name: Some(format!("P{i}")),
				..Default::default()
			})
			.collect();
		let profile = Profile {
			id: "Multi".to_owned(),
			pages,
			..Default::default()
		};
		let disk = DiskProfile::from_profile(&profile, Path::new("test-config"));
		assert_eq!(disk.pages.len(), MAX_PAGES - 1);
		let val = serde_json::to_value(&disk).unwrap();
		assert_eq!(val["pages"].as_array().unwrap().len(), MAX_PAGES - 1);
	}
}
