use super::profiles::finish_folder_removal;
use crate::shared::{Action, ActionContext, ActionInstance, Context, DEVICES, DeviceInfo, Folder, OPEN_FOLDER, Page, Profile, config_dir, copy_dir};
use crate::store::profiles::{LocksMut, active_page, new_empty_page};

use anyhow::{Context as _, Result, anyhow, bail};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(serde::Serialize)]
pub struct FolderEntry {
	id: u32,
	folder: Folder,
}

#[derive(serde::Serialize)]
pub struct InstanceEdit {
	instance: ActionInstance,
	folder: Option<FolderEntry>,
}

impl From<ActionInstance> for InstanceEdit {
	fn from(instance: ActionInstance) -> Self {
		Self { instance, folder: None }
	}
}

pub fn folder_id(instance: &ActionInstance) -> Option<u32> {
	if instance.action.uuid != OPEN_FOLDER {
		return None;
	}
	u32::try_from(instance.settings.get("folder")?.as_u64()?).ok()
}

pub fn root_references(pages: &[Page]) -> BTreeSet<u32> {
	pages.iter().flat_map(|page| page.keys.iter().flatten()).filter_map(folder_id).collect()
}

pub fn remove_unreferenced(profile: &mut Profile, candidates: BTreeSet<u32>, confirmed_ids: &[u32]) -> Result<Vec<(u32, Folder)>> {
	if candidates.is_empty() {
		return Ok(Vec::new());
	}
	let referenced = root_references(&profile.pages);
	let to_remove: Vec<_> = candidates.difference(&referenced).copied().collect();
	for &id in &to_remove {
		if let Some(folder) = profile.folders.get(&id)
			&& folder.pages.iter().any(|page| page.keys.iter().chain(&page.sliders).chain(&page.infobars).any(Option::is_some))
			&& !confirmed_ids.contains(&id)
		{
			bail!("deleting a folder with configured actions requires confirmation");
		}
	}
	Ok(to_remove.into_iter().filter_map(|id| profile.folders.remove(&id).map(|folder| (id, folder))).collect())
}

pub(super) fn update_profile<T>(device: &str, profile_id: &str, locks: &mut LocksMut<'_>, edit: impl FnOnce(&mut Profile, &DeviceInfo) -> Result<T>) -> Result<T> {
	let dev = DEVICES.get(device).ok_or_else(|| anyhow!("device not found"))?.clone();
	if locks.device_stores.get_selected_profile(device)? != profile_id {
		bail!("the active profile has changed");
	}
	let store = locks.profile_stores.get_profile_store_mut_existing(&dev, profile_id)?;
	let backup = store.value.clone();
	let result = edit(&mut store.value, &dev).and_then(|result| {
		store.save()?;
		Ok(result)
	});
	match result {
		Ok(result) => {
			store.value.stale = false;
			Ok(result)
		}
		Err(error) => {
			store.value = backup;
			Err(error)
		}
	}
}

fn next_folder_id(profile: &mut Profile) -> Result<u32> {
	let mut id = profile.next_folder_id;
	if let Some((&last, _)) = profile.folders.last_key_value() {
		id = id.max(last.checked_add(1).ok_or_else(|| anyhow!("folder IDs exhausted"))?);
	}
	profile.next_folder_id = id.checked_add(1).ok_or_else(|| anyhow!("folder IDs exhausted"))?;
	Ok(id)
}

fn default_folder(dev: &DeviceInfo, name: String) -> Folder {
	Folder {
		name,
		pages: vec![Page {
			id: Some(0),
			..new_empty_page(dev, None)
		}],
		next_page_id: 1,
	}
}

fn empty_key<'a>(profile: &'a mut Profile, context: &Context) -> Result<&'a mut Option<ActionInstance>> {
	let slot = root_key(profile, context)?;
	if slot.is_some() {
		bail!("the destination key is occupied");
	}
	Ok(slot)
}

fn root_key<'a>(profile: &'a mut Profile, context: &Context) -> Result<&'a mut Option<ActionInstance>> {
	if context.controller != "Keypad" || context.folder.is_some() {
		bail!("folder keys belong on the keypad at the root of the profile");
	}
	profile
		.pages
		.get_mut(context.page as usize)
		.and_then(|page| page.keys.get_mut(context.position as usize))
		.ok_or_else(|| anyhow!("folder key position not found"))
}

pub fn create(locks: &mut LocksMut<'_>, context: Context, action: Action, name: Option<&str>) -> Result<InstanceEdit> {
	let name = name.map(str::trim).filter(|name| !name.is_empty() && name.chars().count() <= 80).unwrap_or("Folder").to_owned();
	let edit = update_profile(&context.device, &context.profile, locks, |profile, dev| {
		empty_key(profile, &context)?;
		let id = next_folder_id(profile)?;
		let folder = default_folder(dev, name);
		let instance = ActionInstance {
			context: ActionContext::from_context(context.clone(), 0),
			states: action.states.clone(),
			action,
			settings: serde_json::json!({ "folder": id }),
			close_app_on_hold: false,
			show_app_running: false,
			current_state: 0,
			children: None,
		};
		*empty_key(profile, &context)? = Some(instance.clone());
		profile.folders.insert(id, folder.clone());
		Ok(InstanceEdit {
			instance,
			folder: Some(FolderEntry { id, folder }),
		})
	})?;
	Ok(edit)
}

pub fn move_or_copy(locks: &mut LocksMut<'_>, instance: ActionInstance, source: &Context, destination: &Context, retain: bool) -> Result<InstanceEdit> {
	if source.device != destination.device || source.profile != destination.profile {
		bail!("folder keys can only be moved or copied within their profile");
	}
	let image_root = config_dir().join("images").join(&source.device).join(&source.profile);
	let mut images = ImageCopies::default();
	let edit = update_profile(&source.device, &source.profile, locks, |profile, dev| {
		empty_key(profile, destination)?;
		let new_context = ActionContext::from_context(destination.clone(), 0);
		let mut copied_key = instance.clone();
		images.relocate_instance(&image_root, &mut copied_key, new_context)?;
		let folder = if retain {
			let original = folder_id(&instance)
				.and_then(|id| profile.folders.get(&id))
				.cloned()
				.unwrap_or_else(|| default_folder(dev, "Folder".to_owned()));
			let id = next_folder_id(profile)?;
			let folder = duplicate_folder(original, id, &image_root, &mut images)?;
			profile.folders.insert(id, folder.clone());
			if let Some(settings) = copied_key.settings.as_object_mut() {
				settings.insert("folder".to_owned(), id.into());
			} else {
				copied_key.settings = serde_json::json!({ "folder": id });
			}
			Some(FolderEntry { id, folder })
		} else {
			*root_key(profile, source)? = None;
			None
		};
		*empty_key(profile, destination)? = Some(copied_key.clone());
		Ok(InstanceEdit { instance: copied_key, folder })
	})?;
	images.committed = true;
	if !retain {
		remove_image_dir(&image_root.join(image_directory_name(&instance.context)));
	}
	Ok(edit)
}

pub fn link_orphan(locks: &mut LocksMut<'_>, context: ActionContext, settings: serde_json::Value) -> Result<()> {
	let id = settings
		.get("folder")
		.and_then(serde_json::Value::as_u64)
		.and_then(|id| u32::try_from(id).ok())
		.ok_or_else(|| anyhow!("a legacy folder must be selected"))?;
	update_profile(&context.device, &context.profile, locks, |profile, _| {
		if !profile.folders.contains_key(&id) || root_references(&profile.pages).contains(&id) {
			bail!("the folder is missing or already assigned to a key");
		}
		let slot = root_key(profile, &(&context).into())?;
		let key = slot
			.as_ref()
			.filter(|key| key.context == context && key.action.uuid == OPEN_FOLDER)
			.ok_or_else(|| anyhow!("folder key not found"))?;
		let existing_id = folder_id(key);
		if existing_id.is_some_and(|id| profile.folders.contains_key(&id)) {
			bail!("the key already has a folder");
		}
		root_key(profile, &(&context).into())?.as_mut().unwrap().settings = settings;
		Ok(())
	})?;
	Ok(())
}

pub async fn remove(locks: &mut LocksMut<'_>, instance: ActionInstance, confirmed_ids: &[u32]) -> Result<Option<u32>> {
	let context: Context = (&instance.context).into();
	let (profile, active) = active_page(&context.device, &locks.profile_stores, &mut locks.device_stores)?;
	let old_page = active.folder.and_then(|_| profile.page_at(active)).cloned();
	let visible = profile.id == context.profile && active == context.address();
	let (profile, removed) = update_profile(&context.device, &context.profile, locks, |profile, _| {
		*root_key(profile, &context)? = None;
		let removed = remove_unreferenced(profile, folder_id(&instance).into_iter().collect(), confirmed_ids)?;
		Ok((profile.clone(), removed))
	})?;
	let deleted_id = removed.first().map(|(id, _)| *id);
	let _ = crate::events::outbound::will_appear::will_disappear(&instance, visible).await;
	remove_image_dir(&config_dir().join("images").join(&context.device).join(&context.profile).join(image_directory_name(&instance.context)));
	finish_folder_removal(&context.device, &profile, active.folder, old_page.as_ref(), removed, locks).await?;
	Ok(deleted_id)
}

fn duplicate_folder(mut folder: Folder, id: u32, image_root: &Path, images: &mut ImageCopies) -> Result<Folder> {
	for page in &mut folder.pages {
		for instance in page.keys.iter_mut().chain(&mut page.sliders).chain(&mut page.infobars).flatten() {
			let mut destination = instance.context.clone();
			destination.folder = Some(id);
			images.relocate_instance(image_root, instance, destination)?;
		}
	}
	Ok(folder)
}

fn image_directory_name(context: &ActionContext) -> String {
	format!("{}.{}.{}.{}", context.address(), context.controller, context.position, context.index)
}

fn remove_image_dir(dir: &Path) {
	if let Err(error) = fs::remove_dir_all(dir)
		&& error.kind() != std::io::ErrorKind::NotFound
	{
		log::warn!("Failed to remove images from {}: {error}", dir.display());
	}
}

#[derive(Default)]
struct ImageCopies {
	created: Vec<PathBuf>,
	committed: bool,
}

impl ImageCopies {
	fn relocate_instance(&mut self, root: &Path, instance: &mut ActionInstance, destination: ActionContext) -> Result<()> {
		let old_dir = root.join(image_directory_name(&instance.context));
		let new_dir = root.join(image_directory_name(&destination));
		let has_saved_images = old_dir.try_exists()?;
		let has_inline_images = instance
			.states
			.iter()
			.any(|state| state.image.starts_with("data:") || state.image_override.as_deref().is_some_and(|image| image.starts_with("data:")));
		if has_saved_images || has_inline_images {
			fs::create_dir_all(root)?;
			fs::create_dir(&new_dir).with_context(|| format!("creating {}", new_dir.display()))?;
			self.created.push(new_dir.clone());
			if has_saved_images {
				copy_dir(&old_dir, &new_dir)?;
			}
		}
		for state in &mut instance.states {
			for image in std::iter::once(&mut state.image).chain(state.image_override.iter_mut()) {
				if let Ok(relative) = Path::new(image).strip_prefix(&old_dir) {
					*image = new_dir.join(relative).to_string_lossy().into_owned();
				}
			}
		}
		instance.context = destination;
		if let Some(children) = &mut instance.children {
			for child in children {
				let child_destination = ActionContext {
					index: child.context.index,
					..instance.context.clone()
				};
				self.relocate_instance(root, child, child_destination)?;
			}
		}
		Ok(())
	}
}

impl Drop for ImageCopies {
	fn drop(&mut self) {
		if !self.committed {
			for dir in &self.created {
				remove_image_dir(dir);
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn action(uuid: &str, folder: Option<u32>, page: u32, position: u8) -> ActionInstance {
		let action: Action = serde_json::from_value(serde_json::json!({
			"name": "Test",
			"uuid": uuid,
			"plugin": "opendeck",
			"states": [{}],
		}))
		.unwrap();
		ActionInstance {
			context: ActionContext {
				device: "sd-test".to_owned(),
				profile: "Default".to_owned(),
				folder,
				page,
				controller: "Keypad".to_owned(),
				position,
				index: 0,
			},
			states: action.states.clone(),
			action,
			current_state: 0,
			settings: serde_json::json!({}),
			close_app_on_hold: false,
			show_app_running: false,
			children: None,
		}
	}

	fn folder(name: &str, page: Page) -> Folder {
		Folder {
			name: name.to_owned(),
			pages: vec![page],
			next_page_id: 8,
		}
	}

	#[test]
	fn duplicate_names_and_stale_counter_do_not_reuse_folder_ids() {
		let empty = folder("Folder", Page::default());
		let mut profile = Profile {
			folders: [(0, empty.clone()), (5, empty.clone())].into(),
			..Default::default()
		};
		let new_id = next_folder_id(&mut profile).unwrap();
		assert_eq!(new_id, 6);
		profile.folders.insert(new_id, empty);
		assert_eq!(profile.folders.len(), 3);
		profile.folders.remove(&new_id);
		assert_eq!(next_folder_id(&mut profile).unwrap(), 7);
	}

	#[test]
	fn deleting_a_reference_preserves_shared_and_unlinked_folders() {
		let mut key = action(OPEN_FOLDER, None, 0, 1);
		key.settings = serde_json::json!({ "folder": 0 });
		let filled = folder(
			"Work",
			Page {
				id: Some(0),
				keys: vec![None, Some(action("opendeck.gotopage", Some(0), 0, 1))],
				..Default::default()
			},
		);
		let empty = folder("Legacy", Page::default());
		let mut profile = Profile {
			pages: vec![Page {
				keys: vec![None, Some(key)],
				..Default::default()
			}],
			folders: [(0, filled), (1, empty.clone()), (2, empty)].into(),
			..Default::default()
		};
		assert!(remove_unreferenced(&mut profile, [0].into(), &[]).unwrap().is_empty());
		profile.pages[0].keys[1] = None;
		assert!(remove_unreferenced(&mut profile, [0, 2].into(), &[1]).is_err());
		assert_eq!(profile.folders.len(), 3);
		let removed = remove_unreferenced(&mut profile, [0, 2].into(), &[0]).unwrap();
		assert_eq!(removed.iter().map(|(id, _)| *id).collect::<Vec<_>>(), [0, 2]);
		assert_eq!(profile.folders.keys().copied().collect::<Vec<_>>(), [1]);
	}

	struct TestDir(PathBuf);

	impl TestDir {
		fn new() -> Self {
			let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
			let path = std::env::temp_dir().join(format!("opendeck-folder-copy-{}-{stamp}", std::process::id()));
			fs::create_dir(&path).unwrap();
			Self(path)
		}
	}

	impl Drop for TestDir {
		fn drop(&mut self) {
			remove_image_dir(&self.0);
		}
	}

	#[test]
	fn copying_retains_page_targets_settings_and_independent_images() {
		let dir = TestDir::new();
		let root = &dir.0;
		let mut parent = action("opendeck.multiaction", Some(3), 7, 1);
		let mut child = action("opendeck.gotopage", Some(3), 7, 1);
		child.context.index = 2;
		child.settings = serde_json::json!({ "pageId": 7 });
		let child_dir = root.join(image_directory_name(&child.context));
		fs::create_dir(&child_dir).unwrap();
		let source_image = child_dir.join("0-user.png");
		fs::write(&source_image, b"original").unwrap();
		child.states[0].image_override = Some(source_image.to_string_lossy().into_owned());
		parent.children = Some(vec![child]);
		let original = folder(
			"Music",
			Page {
				id: Some(7),
				keys: vec![None, Some(parent)],
				..Default::default()
			},
		);
		let destination = {
			let mut staged = ImageCopies::default();
			let copy = duplicate_folder(original.clone(), 4, root, &mut staged).unwrap();
			assert_eq!(copy.pages[0].id, Some(7));
			assert_eq!(copy.next_page_id, 8);
			let parent = copy.pages[0].keys[1].as_ref().unwrap();
			let child = &parent.children.as_ref().unwrap()[0];
			assert_eq!(parent.context.folder, Some(4));
			assert_eq!(child.context.folder, Some(4));
			assert_eq!(child.context.index, 2);
			assert_eq!(child.settings["pageId"], 7);
			let destination = PathBuf::from(child.states[0].image_override.as_ref().unwrap());
			assert_ne!(destination, source_image);
			assert_eq!(fs::read(&destination).unwrap(), b"original");
			destination
		};
		assert!(!destination.exists());
		assert_eq!(fs::read(&source_image).unwrap(), b"original");
		let mut staged = ImageCopies::default();
		duplicate_folder(original, 4, root, &mut staged).unwrap();
		staged.committed = true;
		drop(staged);
		fs::write(destination, b"copy").unwrap();
		assert_eq!(fs::read(source_image).unwrap(), b"original");
	}
}
