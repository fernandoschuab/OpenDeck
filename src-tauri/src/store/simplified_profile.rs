//! Duplicates of many structs to facilitate saving profiles to disk in a format that can be transferred between devices or systems.

use crate::shared::{Action, ActionContext, ActionInstance, ActionState, MAX_PAGES, Page, Profile};

use std::{
	fs,
	path::{Path, PathBuf},
};

use path_slash::{PathBufExt, PathExt};
use serde::{Deserialize, Serialize};

#[derive(Clone, serde_with::SerializeDisplay, serde_with::DeserializeFromStr)]
pub struct DiskActionContext {
	pub page: u8,
	pub controller: String,
	pub position: u8,
	pub index: u16,
}

impl std::fmt::Display for DiskActionContext {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}.{}.{}.{}", self.page, self.controller, self.position, self.index)
	}
}

impl std::str::FromStr for DiskActionContext {
	type Err = std::num::ParseIntError;
	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let segments: Vec<&str> = s.split('.').collect();
		let len = segments.len();
		let index = u16::from_str(segments[len - 1])?;
		let position = u8::from_str(segments[len - 2])?;
		let controller = segments[len - 3].to_owned();
		let page = if len == 4 || len >= 6 {
			u8::from_str(segments[len - 4])?
		} else {
			0
		};
		Ok(Self {
			page,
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
			controller: self.controller,
			position: self.position,
			index: self.index,
		}
	}
}

#[derive(Serialize, Deserialize)]
pub struct DiskActionInstance {
	pub action: Action,
	pub context: DiskActionContext,
	pub states: Vec<ActionState>,
	pub current_state: u16,
	pub settings: serde_json::Value,
	pub children: Option<Vec<DiskActionInstance>>,
}

impl From<ActionInstance> for DiskActionInstance {
	fn from(mut value: ActionInstance) -> Self {
		let disk_context: DiskActionContext = value.context.clone().into();
		let config_dir = crate::shared::config_dir();
		let image_dir = config_dir.join("images").join(&value.context.device).join(&value.context.profile).join(disk_context.to_string());

		let normalise_path = |value: &str| -> String {
			let path = Path::new(value);
			if path.starts_with(&image_dir) {
				path.strip_prefix(&image_dir).unwrap().to_slash_lossy().into_owned()
			} else if path.starts_with(&config_dir) {
				path.strip_prefix(&config_dir).unwrap().to_slash_lossy().into_owned()
			} else {
				path.to_slash_lossy().into_owned()
			}
		};

		let normalise_image = |index: usize, image: &mut String, suffix: &str| {
			if image.trim() == "data:" {
				*image = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVQIW2NgYGD4DwABBAEAwS2OUAAAAABJRU5ErkJggg==".to_owned();
			}

			if image.starts_with("data:") && image.contains('/') && image.contains(',') {
				let mut extension = image.split_once('/').unwrap().1.split_once(',').unwrap().0;
				if extension.contains(';') {
					extension = extension.split_once(';').unwrap().0;
				}
				if extension.contains('+') {
					extension = extension.split_once('+').unwrap().0;
				}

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
			children: value.children.map(|c| c.into_iter().map(|v| v.into()).collect()),
		}
	}
}

impl DiskActionInstance {
	fn into_action_instance(self, path: &Path) -> ActionInstance {
		let config_dir = crate::shared::config_dir();
		let mut iter = path.strip_prefix(&config_dir).unwrap().iter();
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
				if !candidate.exists() && self.context.page == 0 {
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
			children: self.children.map(|c| c.into_iter().map(|v| v.into_action_instance(path)).collect()),
		}
	}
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

fn page_to_disk(page: &Page) -> DiskPage {
	DiskPage {
		name: page.name.clone(),
		keys: page.keys.clone().into_iter().map(|x| x.map(|v| v.into())).collect(),
		sliders: page.sliders.clone().into_iter().map(|x| x.map(|v| v.into())).collect(),
		infobars: page.infobars.clone().into_iter().map(|x| x.map(|v| v.into())).collect(),
	}
}

fn page_from_disk(name: Option<String>, keys: Vec<Option<DiskActionInstance>>, sliders: Vec<Option<DiskActionInstance>>, infobars: Vec<Option<DiskActionInstance>>, path: &Path) -> Page {
	Page {
		name,
		keys: keys.into_iter().map(|x| x.map(|v| v.into_action_instance(path))).collect(),
		sliders: sliders.into_iter().map(|x| x.map(|v| v.into_action_instance(path))).collect(),
		infobars: infobars.into_iter().map(|x| x.map(|v| v.into_action_instance(path))).collect(),
	}
}

impl From<&Profile> for DiskProfile {
	fn from(value: &Profile) -> Self {
		let first = value.pages.first().cloned().unwrap_or_default();
		let first_disk = page_to_disk(&first);
		let extra_pages = value.pages.iter().skip(1).take(MAX_PAGES.saturating_sub(1)).map(page_to_disk).collect();
		Self {
			page_zero_name: first_disk.name,
			keys: first_disk.keys,
			sliders: first_disk.sliders,
			infobars: first_disk.infobars,
			pages: extra_pages,
		}
	}
}

impl DiskProfile {
	fn into_profile(self, path: &Path) -> Profile {
		let config_dir = crate::shared::config_dir();
		let mut iter = path.strip_prefix(config_dir).unwrap().iter();
		let _ = iter.nth(1);
		let mut id = iter.map(|x| x.to_string_lossy()).collect::<Vec<_>>().join("/");
		id = id[..id.len() - 5].to_owned();

		let mut pages = vec![page_from_disk(self.page_zero_name, self.keys, self.sliders, self.infobars, path)];
		if self.pages.len() >= MAX_PAGES {
			log::warn!("Profile {} exceeds MAX_PAGES ({}); truncating extra pages", id, MAX_PAGES);
		}
		for extra in self.pages.into_iter().take(MAX_PAGES.saturating_sub(1)) {
			pages.push(page_from_disk(extra.name, extra.keys, extra.sliders, extra.infobars, path));
		}

		Profile {
			id,
			pages,
			stale: false,
		}
	}
}

impl super::FromAndIntoDiskValue for Profile {
	fn into_value(&self) -> Result<serde_json::Value, serde_json::Error> {
		let disk: DiskProfile = self.into();
		serde_json::to_value(disk)
	}
	fn from_value(value: serde_json::Value, path: &Path) -> Result<Profile, serde_json::Error> {
		let disk: DiskProfile = serde_json::from_value(value)?;
		Ok(disk.into_profile(path))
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
	fn disk_profile_omits_pages_key_for_single_page() {
		let profile = Profile {
			id: "Default".to_owned(),
			pages: vec![Page::default()],
			stale: false,
		};
		let val = serde_json::to_value(DiskProfile::from(&profile)).unwrap();
		assert!(val.get("keys").is_some());
		assert!(val.get("sliders").is_some());
		assert!(val.get("pages").is_none());
	}

	#[test]
	fn disk_profile_serializes_extra_pages_and_caps_at_max() {
		let pages = (0..12).map(|i| Page { name: Some(format!("P{i}")), ..Default::default() }).collect();
		let profile = Profile {
			id: "Multi".to_owned(),
			pages,
			stale: false,
		};
		let disk = DiskProfile::from(&profile);
		assert_eq!(disk.pages.len(), MAX_PAGES - 1);
		let val = serde_json::to_value(&disk).unwrap();
		assert_eq!(val["pages"].as_array().unwrap().len(), MAX_PAGES - 1);
	}
}
