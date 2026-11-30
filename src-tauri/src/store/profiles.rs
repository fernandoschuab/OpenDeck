use super::Store;

use crate::shared::{ActionInstance, DEVICES, DeviceInfo, MAX_PAGES, Page, PageAddress, Profile, config_dir, copy_dir, initialise_encoder_layout};

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::LazyLock;

use anyhow::{Context, anyhow};
use serde::{Deserialize, Serialize};
use tokio::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

pub struct ProfileStores {
	stores: HashMap<String, Store<Profile>>,
}

impl ProfileStores {
	fn canonical_id(device: &str, id: &str) -> String {
		if cfg!(target_os = "windows") {
			PathBuf::from(device).join(id.replace('/', "\\")).to_str().unwrap().to_owned()
		} else {
			PathBuf::from(device).join(id).to_str().unwrap().to_owned()
		}
	}

	pub fn get_profile_store(&self, device: &DeviceInfo, id: &str) -> Result<&Store<Profile>, anyhow::Error> {
		self.stores.get(&Self::canonical_id(&device.id, id)).ok_or_else(|| anyhow!("profile not found"))
	}

	pub async fn get_profile_store_mut(&mut self, device: &DeviceInfo, id: &str) -> Result<&mut Store<Profile>, anyhow::Error> {
		let canonical_id = Self::canonical_id(&device.id, id);
		if self.stores.contains_key(&canonical_id) {
			Ok(self.stores.get_mut(&canonical_id).unwrap())
		} else {
			let default = Profile {
				id: id.to_owned(),
				pages: vec![Page::default()],
				..Default::default()
			};

			let mut store = Store::new(&canonical_id, &config_dir().join("profiles"), default).context(format!("Failed to create store for profile {}", canonical_id))?;
			if store.value.pages.is_empty() {
				store.value.pages.push(Page::default());
			}
			for page in store.value.all_pages_mut() {
				page.keys.resize((device.rows * device.columns + device.touchpoints) as usize, None);
				page.sliders.resize(device.encoders as usize, None);
				page.infobars.resize(device.infobars as usize, None);
			}

			let categories = crate::shared::CATEGORIES.read().await;
			let actions = categories.values().flat_map(|v| v.actions.iter()).collect::<Vec<_>>();
			let plugins_dir = config_dir().join("plugins");
			let registered = crate::events::registered_plugins().await;
			let keep_instance = |instance: &ActionInstance| -> bool {
				instance.action.plugin == "opendeck"
					|| (plugins_dir.join(&instance.action.plugin).exists() && (!registered.contains(&instance.action.plugin) || actions.iter().any(|v| v.uuid == instance.action.uuid)))
			};
			for page in store.value.all_pages_mut() {
				for slot in page.keys.iter_mut().chain(page.sliders.iter_mut()).chain(page.infobars.iter_mut()) {
					if let Some(instance) = slot {
						if !keep_instance(instance) {
							*slot = None;
						} else if let Some(children) = &mut instance.children {
							children.retain_mut(|child| keep_instance(child));
						}
					}
				}

				// We need to populate instances from a profile without encoders or without parsed layouts with them
				for instance in page.sliders.iter_mut().flatten() {
					// Populate encoder data using the manifest action if missing
					if instance.action.encoder.is_none()
						&& let Some(action) = actions.iter().find(|a| a.uuid == *instance.action.uuid)
					{
						instance.action.encoder = action.encoder.clone();
					}

					// Load encoder layout if not yet parsed
					let _ = initialise_encoder_layout(&mut instance.action, None);
				}
			}

			store.save()?;

			self.stores.insert(canonical_id.clone(), store);
			Ok(self.stores.get_mut(&canonical_id).unwrap())
		}
	}

	pub fn remove_profile(&mut self, device: &str, id: &str) {
		self.stores.remove(&Self::canonical_id(device, id));
	}

	pub fn get_profile_store_mut_existing(&mut self, device: &DeviceInfo, id: &str) -> Result<&mut Store<Profile>, anyhow::Error> {
		self.stores.get_mut(&Self::canonical_id(&device.id, id)).ok_or_else(|| anyhow!("profile not found"))
	}

	pub fn delete_profile(&mut self, device: &str, id: &str) {
		self.remove_profile(device, id);
		let config_dir = config_dir();
		#[cfg(target_os = "windows")]
		let id = &id.replace('/', "\\");
		let path = config_dir.join("profiles").join(device).join(format!("{id}.json"));
		let _ = fs::remove_file(&path);
		// This is safe as `remove_dir` errors if the directory is not empty.
		let _ = fs::remove_dir(path.parent().unwrap());
		let images_path = config_dir.join("images").join(device).join(id);
		let _ = fs::remove_dir_all(images_path);
	}

	pub async fn rename_profile(&mut self, device: &DeviceInfo, old_id: &str, new_id: &str, retain: bool) -> Result<(), anyhow::Error> {
		if !retain {
			// Remove from the store but don't delete the file
			self.remove_profile(&device.id, old_id);
		}

		let config_dir = config_dir();

		// Construct old and new paths (handling Windows path separators)
		#[cfg(target_os = "windows")]
		let old_path_id = old_id.replace('/', "\\");
		#[cfg(not(target_os = "windows"))]
		let old_path_id = old_id;

		#[cfg(target_os = "windows")]
		let new_path_id = new_id.replace('/', "\\");
		#[cfg(not(target_os = "windows"))]
		let new_path_id = new_id;

		let old_path = config_dir.join("profiles").join(&device.id).join(format!("{}.json", old_path_id));
		let new_path = config_dir.join("profiles").join(&device.id).join(format!("{}.json", new_path_id));

		// Create parent directory for new path if it doesn't exist
		if let Some(parent) = new_path.parent() {
			fs::create_dir_all(parent)?;
		}

		// Rename the profile file
		if !retain {
			fs::rename(&old_path, &new_path)?;

			// Clean up empty old directory if profile was in a folder
			if let Some(parent) = old_path.parent() {
				// This is safe as `remove_dir` errors if the directory is not empty.
				let _ = fs::remove_dir(parent);
			}
		} else {
			fs::copy(&old_path, &new_path)?;
		}

		// Rename images directory if it exists
		let old_images_path = config_dir.join("images").join(&device.id).join(old_path_id);
		let new_images_path = config_dir.join("images").join(&device.id).join(new_path_id);

		if old_images_path.exists() {
			if let Some(parent) = new_images_path.parent() {
				fs::create_dir_all(parent)?;
			}

			if !retain {
				fs::rename(&old_images_path, &new_images_path)?;

				// Clean up empty old images directory
				if let Some(parent) = old_images_path.parent() {
					// This is safe as `remove_dir` errors if the directory is not empty.
					let _ = fs::remove_dir(parent);
				}
			} else {
				copy_dir(&old_images_path, &new_images_path)?;
			}
		}

		// Reload the new profile
		self.get_profile_store_mut(device, new_id).await?;

		Ok(())
	}

	pub fn all_from_plugin(&self, plugin: &str) -> Vec<crate::shared::ActionContext> {
		let mut all = vec![];
		for store in self.stores.values() {
			for page in store.value.all_pages() {
				for instance in page.keys.iter().chain(&page.sliders).chain(&page.infobars).flatten() {
					if instance.action.plugin == plugin {
						all.push(instance.context.clone());
					} else if let Some(children) = &instance.children {
						for child in children {
							if child.action.plugin == plugin {
								all.push(child.context.clone());
							}
						}
					}
				}
			}
		}
		all
	}
}

#[derive(Serialize, Deserialize)]
pub struct DeviceConfig {
	pub selected_profile: String,
	#[serde(default, skip_serializing_if = "HashMap::is_empty")]
	pub selected_pages: HashMap<String, u8>,
}

impl super::NotProfile for DeviceConfig {}

pub struct DeviceStores {
	stores: HashMap<String, Store<DeviceConfig>>,
	folder_views: HashMap<String, (String, PageAddress)>,
}

impl DeviceStores {
	fn ensure_store(&mut self, device: &str) -> Result<&mut Store<DeviceConfig>, anyhow::Error> {
		if !self.stores.contains_key(device) {
			let default = DeviceConfig {
				selected_profile: "Default".to_owned(),
				selected_pages: HashMap::new(),
			};

			let store = Store::new(device, &config_dir().join("profiles"), default).context(format!("Failed to create store for device config {}", device))?;
			store.save()?;

			self.stores.insert(device.to_owned(), store);
		}
		Ok(self.stores.get_mut(device).unwrap())
	}

	pub fn get_selected_profile(&mut self, device: &str) -> Result<String, anyhow::Error> {
		let from_store = self.ensure_store(device)?.value.selected_profile.clone();
		let all = get_device_profiles(device)?;
		if all.contains(&from_store) { Ok(from_store) } else { Ok(all.first().unwrap().clone()) }
	}

	pub fn set_selected_profile(&mut self, device: &str, id: String) -> Result<(), anyhow::Error> {
		let store = self.ensure_store(device)?;
		store.value.selected_profile = id;
		store.save()?;
		Ok(())
	}

	pub fn get_selected_page(&mut self, device: &str, profile_id: &str, page_count: usize) -> Result<u8, anyhow::Error> {
		let store = self.ensure_store(device)?;
		let saved = store.value.selected_pages.get(profile_id).copied().unwrap_or(0);
		let max_page = page_count.saturating_sub(1).min(MAX_PAGES.saturating_sub(1)) as u8;
		Ok(saved.min(max_page))
	}

	pub fn set_selected_page(&mut self, device: &str, profile_id: &str, page: u8) -> Result<(), anyhow::Error> {
		if page as usize >= MAX_PAGES {
			anyhow::bail!("page index out of bounds: {}", page);
		}
		let store = self.ensure_store(device)?;
		if page == 0 {
			store.value.selected_pages.remove(profile_id);
		} else {
			store.value.selected_pages.insert(profile_id.to_owned(), page);
		}
		store.save()?;
		Ok(())
	}

	pub fn active_address(&mut self, device: &str, profile: &Profile) -> Result<PageAddress, anyhow::Error> {
		if let Some((id, location)) = self.folder_views.get(device)
			&& id == &profile.id
			&& profile.page_at(*location).is_some()
		{
			return Ok(*location);
		}
		let page = self.get_selected_page(device, &profile.id, profile.pages.len())?;
		Ok(PageAddress { folder: None, page: u32::from(page) })
	}

	pub fn select_address(&mut self, device: &str, profile: &str, address: PageAddress) -> Result<(), anyhow::Error> {
		if address.folder.is_some() {
			self.folder_views.insert(device.to_owned(), (profile.to_owned(), address));
		} else {
			self.set_selected_page(device, profile, u8::try_from(address.page)?)?;
			self.clear_folder_view(device);
		}
		Ok(())
	}

	pub fn clear_folder_view(&mut self, device: &str) {
		self.folder_views.remove(device);
	}

	pub fn remove_selected_page(&mut self, device: &str, profile_id: &str) -> Result<(), anyhow::Error> {
		let store = self.ensure_store(device)?;
		if store.value.selected_pages.remove(profile_id).is_some() {
			store.save()?;
		}
		Ok(())
	}

	pub fn rename_selected_page(&mut self, device: &str, old_id: &str, new_id: &str, retain: bool) -> Result<(), anyhow::Error> {
		let store = self.ensure_store(device)?;
		let entry = if retain {
			store.value.selected_pages.get(old_id).copied()
		} else {
			store.value.selected_pages.remove(old_id)
		};
		if let Some(page) = entry {
			store.value.selected_pages.insert(new_id.to_owned(), page);
			store.save()?;
		}
		Ok(())
	}
}

pub fn get_device_profiles(device: &str) -> Result<Vec<String>, anyhow::Error> {
	let mut profiles: Vec<String> = vec![];

	let device_path = config_dir().join("profiles").join(device);
	fs::create_dir_all(&device_path)?;
	let entries = fs::read_dir(device_path)?;

	for entry in entries.flatten() {
		if entry.path().is_file() {
			let mut id = entry.file_name().to_string_lossy().into_owned();
			if id.ends_with(".json") {
				id.truncate(id.len() - 5);
			} else if id.ends_with(".json.bak") {
				id.truncate(id.len() - 9);
			} else if id.ends_with(".json.temp") {
				id.truncate(id.len() - 10);
			} else {
				continue;
			}
			profiles.push(id);
		} else if entry.path().is_dir() {
			let entries = fs::read_dir(entry.path())?;
			for subentry in entries.flatten() {
				if subentry.path().is_file() {
					let mut id = format!("{}/{}", entry.file_name().to_string_lossy(), subentry.file_name().to_string_lossy());
					if id.ends_with(".json") {
						id.truncate(id.len() - 5);
					} else if id.ends_with(".json.bak") {
						id.truncate(id.len() - 9);
					} else if id.ends_with(".json.temp") {
						id.truncate(id.len() - 10);
					} else {
						continue;
					}
					profiles.push(id);
				}
			}
		}
	}

	if profiles.is_empty() {
		profiles.push("Default".to_owned());
	}

	Ok(profiles)
}

/// A singleton object to contain all active Store instances that hold a profile.
pub static PROFILE_STORES: LazyLock<RwLock<ProfileStores>> = LazyLock::new(|| RwLock::new(ProfileStores { stores: HashMap::new() }));

/// A singleton object to manage Store instances for device configurations.
pub static DEVICE_STORES: LazyLock<RwLock<DeviceStores>> = LazyLock::new(|| {
	RwLock::new(DeviceStores {
		stores: HashMap::new(),
		folder_views: HashMap::new(),
	})
});

pub struct Locks<'a> {
	#[allow(dead_code)]
	pub device_stores: RwLockReadGuard<'a, DeviceStores>,
	pub profile_stores: RwLockReadGuard<'a, ProfileStores>,
}

pub async fn acquire_locks() -> Locks<'static> {
	let device_stores = DEVICE_STORES.read().await;
	let profile_stores = PROFILE_STORES.read().await;
	Locks { device_stores, profile_stores }
}

pub struct LocksMut<'a> {
	pub device_stores: RwLockWriteGuard<'a, DeviceStores>,
	pub profile_stores: RwLockWriteGuard<'a, ProfileStores>,
}

pub async fn acquire_locks_mut() -> LocksMut<'static> {
	let device_stores = DEVICE_STORES.write().await;
	let profile_stores = PROFILE_STORES.write().await;
	LocksMut { device_stores, profile_stores }
}

pub fn active_page<'a>(device: &str, stores: &'a ProfileStores, selection: &mut DeviceStores) -> Result<(&'a Profile, PageAddress), anyhow::Error> {
	let info = DEVICES.get(device).ok_or_else(|| anyhow!("device not found"))?;
	let id = selection.get_selected_profile(device)?;
	let profile = &stores.get_profile_store(&info, &id)?.value;
	let address = selection.active_address(device, profile)?;
	Ok((profile, address))
}

pub async fn get_slot<'a>(context: &crate::shared::Context, locks: &'a Locks<'_>) -> Result<&'a Option<crate::shared::ActionInstance>, anyhow::Error> {
	let device = DEVICES.get(&context.device).ok_or_else(|| anyhow!("device not found"))?;
	let store = locks.profile_stores.get_profile_store(&device, &context.profile)?;
	let page = store.value.page_at(context.address()).ok_or_else(|| anyhow!("page index out of bounds"))?;

	let configured = match &context.controller[..] {
		"Encoder" => page.sliders.get(context.position as usize).ok_or_else(|| anyhow!("index out of bounds"))?,
		"Infobar" => page.infobars.get(context.position as usize).ok_or_else(|| anyhow!("index out of bounds"))?,
		_ => page.keys.get(context.position as usize).ok_or_else(|| anyhow!("index out of bounds"))?,
	};

	Ok(configured)
}

pub async fn get_slot_mut<'a>(context: &crate::shared::Context, locks: &'a mut LocksMut<'_>) -> Result<&'a mut Option<crate::shared::ActionInstance>, anyhow::Error> {
	if context.is_folder_back() {
		anyhow::bail!("the first key is reserved for returning from the folder");
	}
	let device = DEVICES.get(&context.device).ok_or_else(|| anyhow!("device not found"))?;
	let store = locks.profile_stores.get_profile_store_mut(&device, &context.profile).await?;
	let page = store.value.page_at_mut(context.address()).ok_or_else(|| anyhow!("page index out of bounds"))?;

	let configured = match &context.controller[..] {
		"Encoder" => page.sliders.get_mut(context.position as usize).ok_or_else(|| anyhow!("index out of bounds"))?,
		"Infobar" => page.infobars.get_mut(context.position as usize).ok_or_else(|| anyhow!("index out of bounds"))?,
		_ => page.keys.get_mut(context.position as usize).ok_or_else(|| anyhow!("index out of bounds"))?,
	};

	Ok(configured)
}

pub async fn get_instance<'a>(context: &crate::shared::ActionContext, locks: &'a Locks<'_>) -> Result<Option<&'a crate::shared::ActionInstance>, anyhow::Error> {
	let slot = get_slot(&(context.into()), locks).await?;
	if let Some(instance) = slot {
		if instance.context == *context {
			return Ok(Some(instance));
		} else if let Some(children) = &instance.children {
			for child in children {
				if child.context == *context {
					return Ok(Some(child));
				}
			}
		}
	}
	Ok(None)
}

pub async fn get_instance_mut<'a>(context: &crate::shared::ActionContext, locks: &'a mut LocksMut<'_>) -> Result<Option<&'a mut crate::shared::ActionInstance>, anyhow::Error> {
	let slot = get_slot_mut(&(context.into()), locks).await?;
	if let Some(instance) = slot {
		if instance.context == *context {
			return Ok(Some(instance));
		} else if let Some(children) = &mut instance.children {
			for child in children {
				if child.context == *context {
					return Ok(Some(child));
				}
			}
		}
	}
	Ok(None)
}

pub async fn mark_profile_stale(device_id: &str, locks: &mut LocksMut<'_>) -> Result<(), anyhow::Error> {
	let selected_profile = locks.device_stores.get_selected_profile(device_id)?;
	let device = DEVICES.get(device_id).ok_or_else(|| anyhow!("device not found"))?;
	let store = locks.profile_stores.get_profile_store_mut(&device, &selected_profile).await?;
	store.value.stale = true;
	Ok(())
}

pub async fn save_profile_now(device_id: &str, locks: &mut LocksMut<'_>) -> Result<(), anyhow::Error> {
	let selected_profile = locks.device_stores.get_selected_profile(device_id)?;
	let device = DEVICES.get(device_id).ok_or_else(|| anyhow!("device not found"))?;
	let store = locks.profile_stores.get_profile_store_mut(&device, &selected_profile).await?;

	store.save()?;
	store.value.stale = false;

	Ok(())
}

pub async fn flush_stale_profiles() -> Result<(), anyhow::Error> {
	let mut locks = acquire_locks_mut().await;
	for store in locks.profile_stores.stores.values_mut() {
		if store.value.stale {
			store.save()?;
			store.value.stale = false;
		}
	}
	Ok(())
}

fn update_instance_page_paths(instance: &mut ActionInstance, new_page: u8, profile_images_dir: &std::path::Path) {
	let old_prefix = format!("{}.{}.{}.{}", instance.context.page, instance.context.controller, instance.context.position, instance.context.index);
	let new_prefix = format!("{}.{}.{}.{}", new_page, instance.context.controller, instance.context.position, instance.context.index);
	let old_dir = profile_images_dir.join(&old_prefix);
	let new_dir = profile_images_dir.join(&new_prefix);

	for state in &mut instance.states {
		let img_path = std::path::Path::new(&state.image);
		if img_path.starts_with(&old_dir) {
			state.image = new_dir.join(img_path.strip_prefix(&old_dir).unwrap()).to_string_lossy().into_owned();
		}
		if let Some(override_img) = state.image_override.as_mut() {
			let ov_path = std::path::Path::new(override_img);
			if ov_path.starts_with(&old_dir) {
				*override_img = new_dir.join(ov_path.strip_prefix(&old_dir).unwrap()).to_string_lossy().into_owned();
			}
		}
	}
	instance.context.page = u32::from(new_page);
	if let Some(children) = &mut instance.children {
		for child in children {
			update_instance_page_paths(child, new_page, profile_images_dir);
		}
	}
}

pub fn reindex_pages_and_images(profile: &mut Profile, device_id: &str) {
	let images_root = config_dir().join("images").join(device_id).join(&profile.id);
	let mut temp_moves: Vec<(PathBuf, PathBuf)> = Vec::new();
	let mut final_moves: Vec<(PathBuf, PathBuf)> = Vec::new();

	for (new_idx, page) in profile.pages.iter_mut().enumerate() {
		let new_page = new_idx as u8;
		for instance in page.keys.iter_mut().flatten().chain(page.sliders.iter_mut().flatten()).chain(page.infobars.iter_mut().flatten()) {
			let old_page = instance.context.page;
			if old_page != u32::from(new_page) && images_root.exists() {
				let mut queue_dir_move = |inst: &ActionInstance| {
					let old_name = format!("{}.{}.{}.{}", inst.context.page, inst.context.controller, inst.context.position, inst.context.index);
					let temp_name = format!("__reindex_{new_page}.{}.{}.{}", inst.context.controller, inst.context.position, inst.context.index);
					let final_name = format!("{new_page}.{}.{}.{}", inst.context.controller, inst.context.position, inst.context.index);
					let old_dir = images_root.join(old_name);
					if old_dir.exists() {
						let temp_dir = images_root.join(temp_name);
						let final_dir = images_root.join(final_name);
						temp_moves.push((old_dir, temp_dir.clone()));
						final_moves.push((temp_dir, final_dir));
					}
				};
				queue_dir_move(instance);
				if let Some(children) = &instance.children {
					for child in children {
						queue_dir_move(child);
					}
				}
			}
			update_instance_page_paths(instance, new_page, &images_root);
		}
	}

	for (src, tmp) in temp_moves {
		let _ = fs::rename(src, tmp);
	}
	for (tmp, dst) in final_moves {
		let _ = fs::rename(tmp, dst);
	}
}

pub fn new_empty_page(device: &DeviceInfo, name: Option<String>) -> Page {
	Page {
		id: None,
		name: name.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty()),
		keys: vec![None; (device.rows * device.columns + device.touchpoints) as usize],
		sliders: vec![None; device.encoders as usize],
		infobars: vec![None; device.infobars as usize],
	}
}

pub fn delete_page_images(device_id: &str, profile_id: &str, page: &Page) {
	let images_root = config_dir().join("images").join(device_id).join(profile_id);
	for instance in page.keys.iter().flatten().chain(page.sliders.iter().flatten()).chain(page.infobars.iter().flatten()) {
		let dir = images_root.join(format!(
			"{}.{}.{}.{}",
			instance.context.address(),
			instance.context.controller,
			instance.context.position,
			instance.context.index
		));
		let _ = fs::remove_dir_all(dir);
		if let Some(children) = &instance.children {
			for child in children {
				let cdir = images_root.join(format!("{}.{}.{}.{}", child.context.address(), child.context.controller, child.context.position, child.context.index));
				let _ = fs::remove_dir_all(cdir);
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::shared::{Action, ActionContext};

	#[test]
	fn selecting_folder_pages_keeps_the_saved_root_origin() {
		let device = "test-device";
		let profile = Profile {
			id: "Work".to_owned(),
			pages: vec![Page::default(); 3],
			folders: [(
				4,
				crate::shared::Folder {
					name: "OBS".to_owned(),
					pages: [0, 15].map(|id| Page { id: Some(id), ..Default::default() }).to_vec(),
					next_page_id: 16,
				},
			)]
			.into(),
			..Default::default()
		};
		let saved = DeviceConfig {
			selected_profile: profile.id.clone(),
			selected_pages: [(profile.id.clone(), 2)].into(),
		};
		let config = Store::new(device, std::path::Path::new("test-config"), saved).unwrap();
		let mut selection = DeviceStores {
			stores: [(device.to_owned(), config)].into(),
			folder_views: HashMap::new(),
		};
		let root = profile.address_at(None, 2).unwrap();
		assert_eq!(selection.active_address(device, &profile).unwrap(), root);
		for index in 0..2 {
			let page = profile.address_at(Some(4), index).unwrap();
			selection.select_address(device, &profile.id, page).unwrap();
			assert_eq!(selection.active_address(device, &profile).unwrap(), page);
		}
		assert_eq!(selection.get_selected_page(device, &profile.id, 3).unwrap(), 2);
		selection.clear_folder_view(device);
		assert_eq!(selection.active_address(device, &profile).unwrap(), root);
	}

	#[test]
	fn update_instance_page_paths_updates_parent_and_children() {
		let dummy_action = Action {
			name: "Test".to_owned(),
			uuid: "test.action".to_owned(),
			plugin: "test.plugin".to_owned(),
			tooltip: String::new(),
			icon: String::new(),
			disable_automatic_states: false,
			visible_in_action_list: true,
			supported_in_multi_actions: true,
			property_inspector: String::new(),
			controllers: vec!["Keypad".to_owned()],
			encoder: None,
			states: vec![],
		};
		let child = ActionInstance {
			action: dummy_action.clone(),
			context: ActionContext {
				device: "sd-1".to_owned(),
				profile: "Default".to_owned(),
				page: 2,
				folder: None,
				controller: "Keypad".to_owned(),
				position: 0,
				index: 1,
			},
			states: vec![],
			current_state: 0,
			settings: serde_json::json!({}),
			close_app_on_hold: false,
			show_app_running: false,
			children: None,
		};
		let mut parent = ActionInstance {
			action: dummy_action,
			context: ActionContext {
				device: "sd-1".to_owned(),
				profile: "Default".to_owned(),
				page: 2,
				folder: None,
				controller: "Keypad".to_owned(),
				position: 0,
				index: 0,
			},
			states: vec![],
			current_state: 0,
			settings: serde_json::json!({}),
			close_app_on_hold: false,
			show_app_running: false,
			children: Some(vec![child]),
		};
		update_instance_page_paths(&mut parent, 1, std::path::Path::new("/tmp/images"));
		assert_eq!(parent.context.page, 1);
		assert_eq!(parent.children.as_ref().unwrap()[0].context.page, 1);
	}
}
