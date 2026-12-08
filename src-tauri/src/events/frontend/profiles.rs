use super::{
	Error,
	folder_keys::{self, update_profile},
};

use crate::shared::{DEVICES, DeviceInfo, Folder, MAX_PAGES, Page, PageAddress, Profile};
use crate::store::profiles::{LocksMut, acquire_locks_mut, active_page, delete_page_images, get_device_profiles, new_empty_page, reindex_pages_and_images, save_profile_now};

use tauri::{AppHandle, Emitter, Manager, command};

#[derive(Clone, serde::Serialize)]
pub struct PageChangedEvent {
	pub device: String,
	pub profile: String,
	pub page: u8,
	pub folder: Option<u32>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub contents: Option<Page>,
}

fn emit_page_changed(device: String, profile: String, page: u8, folder: Option<u32>, contents: Option<Page>) {
	if let Some(app) = crate::APP_HANDLE.get()
		&& let Some(window) = app.get_webview_window("main")
	{
		let _ = window.emit(
			"page_changed",
			PageChangedEvent {
				device,
				profile,
				page,
				folder,
				contents,
			},
		);
	}
}

pub fn wrap_page(current: u8, delta: i16, page_count: usize) -> u8 {
	if page_count <= 1 {
		return 0;
	}
	let len = page_count as i32;
	((current as i32 + delta as i32).rem_euclid(len)) as u8
}

pub fn clamp_swipe_page(current: u8, start: (u16, u16), end: (u16, u16), page_count: usize) -> Option<u8> {
	if page_count <= 1 {
		return None;
	}
	let dx = end.0 as i32 - start.0 as i32;
	let dy = end.1 as i32 - start.1 as i32;
	if dx.abs() < 60 || dx.abs() <= dy.abs() {
		return None;
	}
	let max_page = (page_count - 1) as u8;
	let target = if dx < 0 { current.saturating_add(1).min(max_page) } else { current.saturating_sub(1) };
	(target != current).then_some(target)
}

pub async fn emit_page_visibility(page: &crate::shared::Page, appear: bool) {
	for instance in page.keys.iter().flatten().chain(page.sliders.iter().flatten()).chain(page.infobars.iter().flatten()) {
		if !matches!(instance.action.uuid.as_str(), "opendeck.multiaction" | "opendeck.toggleaction") {
			let _ = if appear {
				crate::events::outbound::will_appear::will_appear(instance).await
			} else {
				crate::events::outbound::will_appear::will_disappear(instance, false).await
			};
		} else if let Some(children) = instance.children.as_ref() {
			for child in children {
				let _ = if appear {
					crate::events::outbound::will_appear::will_appear(child).await
				} else {
					crate::events::outbound::will_appear::will_disappear(child, false).await
				};
			}
		}
	}
}

#[derive(Clone, Copy)]
pub enum Navigation {
	Page(u8),
	Folder(u32),
	Back,
}

pub fn native_page_target(uuid: &str, settings: &serde_json::Value, profile: &Profile, address: PageAddress) -> Option<Result<u8, ()>> {
	let pages = profile.pages_in(address.folder)?;
	let index = profile.page_index(address)? as u8;
	match uuid {
		"opendeck.nextpage" => Some(Ok(wrap_page(index, 1, pages.len()))),
		"opendeck.prevpage" => Some(Ok(wrap_page(index, -1, pages.len()))),
		"opendeck.gotopage" => {
			let index = if address.folder.is_some() {
				settings
					.get("pageId")
					.and_then(serde_json::Value::as_u64)
					.map_or(Some(0), |id| pages.iter().position(|page| page.id.map(u64::from) == Some(id)))
			} else {
				settings.get("page").and_then(serde_json::Value::as_u64).map_or(Some(0), |index| usize::try_from(index).ok())
			};
			Some(index.filter(|&index| index < pages.len()).map(|index| index as u8).ok_or(()))
		}
		_ => None,
	}
}

pub async fn navigate(device: &str, expected: Option<(&str, PageAddress)>, request: Navigation) -> Result<u8, anyhow::Error> {
	let mut locks = acquire_locks_mut().await;
	navigate_locked(device, &mut locks, expected, request).await
}

async fn navigate_locked(device: &str, locks: &mut LocksMut<'_>, expected: Option<(&str, PageAddress)>, request: Navigation) -> Result<u8, anyhow::Error> {
	let (profile, current) = active_page(device, &locks.profile_stores, &mut locks.device_stores)?;
	let id = profile.id.clone();
	let index = profile.page_index(current).ok_or_else(|| anyhow::anyhow!("current page missing"))? as u8;
	if expected.is_some_and(|(profile_id, address)| profile_id != id || address != current) {
		return Ok(index);
	}
	let target = match request {
		Navigation::Page(page) => profile.address_at(current.folder, page),
		Navigation::Folder(folder) => {
			if current.folder.is_some() {
				anyhow::bail!("folders can be opened from the root only");
			}
			profile.address_at(Some(folder), 0)
		}
		Navigation::Back => {
			if current.folder.is_none() {
				return Ok(index);
			}
			let root = locks.device_stores.get_selected_page(device, &id, profile.pages.len())?;
			profile.address_at(None, root)
		}
	}
	.ok_or_else(|| anyhow::anyhow!("destination page not found"))?;
	let target_index = profile.page_index(target).unwrap() as u8;
	if current == target {
		return Ok(index);
	}
	let old_page = profile.page_at(current).cloned();
	let new_page = profile.page_at(target).cloned();
	if let Err(error) = save_profile_now(device, locks).await {
		log::error!("Failed to save profile for device {device}: {error}");
	}
	locks.device_stores.select_address(device, &id, target)?;
	show_transition(device, old_page.as_ref(), new_page.as_ref()).await;
	let contents = if current.folder.is_some() || target.folder.is_some() { new_page } else { None };
	emit_page_changed(device.to_owned(), id, target_index, target.folder, contents);
	Ok(target_index)
}

async fn show_transition(device: &str, old_page: Option<&crate::shared::Page>, new_page: Option<&crate::shared::Page>) {
	crate::events::outbound::keypad::clear_presses(device);
	crate::events::outbound::encoder::clear_presses(device);
	if let Some(page) = old_page {
		emit_page_visibility(page, false).await;
	}
	let _ = crate::events::outbound::devices::clear_screen(device.to_owned()).await;
	if let Some(page) = new_page {
		emit_page_visibility(page, true).await;
	}
}

#[command]
pub async fn open_folder(device: String, profile_id: String, folder: u32) -> Result<(), Error> {
	navigate_editor(&device, &profile_id, None, Navigation::Folder(folder)).await?;
	Ok(())
}

#[command]
pub async fn exit_folder(device: String, profile_id: String, folder: u32) -> Result<(), Error> {
	navigate_editor(&device, &profile_id, Some(folder), Navigation::Back).await?;
	Ok(())
}

#[command]
pub fn get_profiles(device: &str) -> Result<Vec<String>, Error> {
	Ok(get_device_profiles(device)?)
}

#[command]
pub async fn get_selected_profile(device: String) -> Result<crate::shared::Profile, Error> {
	let mut locks = acquire_locks_mut().await;
	if !DEVICES.contains_key(&device) {
		return Err(Error::new(format!("device {device} not found")));
	}

	let selected_profile = locks.device_stores.get_selected_profile(&device)?;
	let profile = locks.profile_stores.get_profile_store(&DEVICES.get(&device).unwrap(), &selected_profile)?;

	Ok(profile.value.clone())
}

fn connected(device: &str) -> Result<DeviceInfo, anyhow::Error> {
	DEVICES.get(device).map(|info| info.clone()).ok_or_else(|| anyhow::anyhow!("device {device} not found"))
}

#[command]
pub async fn set_selected_profile(device: String, id: String) -> Result<(), Error> {
	let mut locks = acquire_locks_mut().await;
	Ok(apply_selected_profile(&device, &id, false, &mut locks).await?)
}

pub async fn switch_existing_profile(device: &str, id: &str) -> Result<(), anyhow::Error> {
	let mut locks = acquire_locks_mut().await;
	switch_existing_profile_locked(device, id, &mut locks).await
}

pub async fn switch_existing_profile_locked(device: &str, id: &str, locks: &mut LocksMut<'_>) -> Result<(), anyhow::Error> {
	if !DEVICES.contains_key(device) || !get_device_profiles(device)?.iter().any(|candidate| candidate == id) {
		return Ok(());
	}
	apply_selected_profile(device, id, true, locks).await
}

async fn apply_selected_profile(device: &str, id: &str, notify_selection: bool, locks: &mut LocksMut<'_>) -> Result<(), anyhow::Error> {
	let dev = connected(device)?;
	let (old_profile, current) = active_page(device, &locks.profile_stores, &mut locks.device_stores)?;
	let same_profile = old_profile.id == id;
	let old_page = old_profile.page_at(current).cloned();
	if let Err(error) = save_profile_now(device, locks).await {
		log::error!("Failed to save profile for device {device}: {error}");
	}
	let store = locks.profile_stores.get_profile_store_mut(&dev, id).await?;
	store.save()?;
	let profile = &store.value;
	let address = if same_profile {
		current
	} else {
		let index = locks.device_stores.get_selected_page(device, id, profile.pages.len())?;
		profile.address_at(None, index).unwrap_or_default()
	};
	let index = profile.page_index(address).unwrap_or_default() as u8;
	let page = profile.page_at(address).cloned();
	locks.device_stores.set_selected_profile(device, id.to_owned())?;
	if !same_profile {
		locks.device_stores.clear_folder_view(device);
		show_transition(device, old_page.as_ref(), page.as_ref()).await;
	} else if let Some(page) = page {
		emit_page_visibility(&page, true).await;
	}
	let event = PageChangedEvent {
		device: device.to_owned(),
		profile: id.to_owned(),
		page: index,
		folder: address.folder,
		contents: None,
	};
	if let Some(window) = crate::APP_HANDLE.get().and_then(|app| app.get_webview_window("main")) {
		let _ = window.emit(if notify_selection { "profile_selected" } else { "page_changed" }, event);
	}
	Ok(())
}

#[command]
pub async fn get_selected_location(device: String) -> Result<PageChangedEvent, Error> {
	let mut locks = acquire_locks_mut().await;
	let (profile, address) = active_page(&device, &locks.profile_stores, &mut locks.device_stores)?;
	Ok(PageChangedEvent {
		device,
		profile: profile.id.clone(),
		page: profile.page_index(address).unwrap_or_default() as u8,
		folder: address.folder,
		contents: None,
	})
}

#[command]
pub async fn get_selected_page(device: String) -> Result<u8, Error> {
	Ok(get_selected_location(device).await?.page)
}

async fn navigate_editor(device: &str, expected_profile: &str, expected_folder: Option<u32>, request: Navigation) -> Result<u8, anyhow::Error> {
	let mut locks = acquire_locks_mut().await;
	let (profile, address) = active_page(device, &locks.profile_stores, &mut locks.device_stores)?;
	if profile.id != expected_profile || address.folder != expected_folder {
		anyhow::bail!("the active profile or folder has changed");
	}
	navigate_locked(device, &mut locks, Some((expected_profile, address)), request).await
}

#[command]
pub async fn set_selected_page(device: String, profile_id: String, page: u8, folder: Option<u32>) -> Result<u8, Error> {
	Ok(navigate_editor(&device, &profile_id, folder, Navigation::Page(page)).await?)
}

enum PageEdit {
	Add(Option<String>),
	Delete(u8, Vec<u32>),
	Rename(u8, Option<String>),
	Reorder(u8, u8),
}

async fn edit_pages(device: &str, expected_profile: &str, expected_folder: Option<u32>, edit: PageEdit) -> Result<Profile, anyhow::Error> {
	let mut locks = acquire_locks_mut().await;
	let dev = connected(device)?;
	let (profile, current) = active_page(device, &locks.profile_stores, &mut locks.device_stores)?;
	if profile.id != expected_profile || current.folder != expected_folder {
		anyhow::bail!("the active profile or folder has changed");
	}
	let id = profile.id.clone();
	let pages = profile.pages_in(current.folder).unwrap();
	let count = pages.len();
	let current_index = profile.page_index(current).unwrap() as u8;
	let old_page = profile.page_at(current).cloned();
	let store = locks.profile_stores.get_profile_store_mut_existing(&dev, &id)?;
	let backup = store.value.clone();
	let mut removed = None;
	let mut removed_folders = Vec::new();
	let mut reindex = false;
	let (new_index, changed_page) = match edit {
		PageEdit::Add(name) => {
			if count >= MAX_PAGES {
				anyhow::bail!("maximum of {MAX_PAGES} pages reached");
			}
			let mut page = new_empty_page(&dev, name);
			if let Some(folder_id) = current.folder {
				let folder = store.value.folders.get_mut(&folder_id).unwrap();
				page.id = Some(folder.next_page_id);
				folder.next_page_id = folder.next_page_id.checked_add(1).ok_or_else(|| anyhow::anyhow!("folder page IDs exhausted"))?;
			}
			store.value.pages_in_mut(current.folder).unwrap().push(page);
			(count as u8, true)
		}
		PageEdit::Delete(index, confirmed_folders) => {
			if count <= 1 || index as usize >= count {
				anyhow::bail!("cannot delete page");
			}
			let page = store.value.pages_in_mut(current.folder).unwrap().remove(index as usize);
			reindex = current.folder.is_none();
			if reindex {
				let candidates = folder_keys::root_references(std::slice::from_ref(&page));
				removed_folders = match folder_keys::remove_unreferenced(&mut store.value, candidates, &confirmed_folders) {
					Ok(removed) => removed,
					Err(error) => {
						store.value = backup;
						return Err(error);
					}
				};
			}
			removed = Some(page);
			let next = if current_index == index {
				index.min((count - 2) as u8)
			} else {
				current_index - u8::from(index < current_index)
			};
			(next, current_index == index)
		}
		PageEdit::Rename(index, name) => {
			let page = store
				.value
				.pages_in_mut(current.folder)
				.unwrap()
				.get_mut(index as usize)
				.ok_or_else(|| anyhow::anyhow!("page index out of bounds"))?;
			page.name = name.map(|name| name.trim().to_owned()).filter(|name| !name.is_empty());
			(current_index, false)
		}
		PageEdit::Reorder(from, to) => {
			if from as usize >= count || to as usize >= count {
				anyhow::bail!("page index out of bounds");
			}
			if from != to {
				let pages = store.value.pages_in_mut(current.folder).unwrap();
				let page = pages.remove(from as usize);
				pages.insert(to as usize, page);
				reindex = current.folder.is_none();
			}
			(reordered_index(current_index, from, to), false)
		}
	};
	if reindex {
		crate::profile_picker::clear(device);
		if let Some(ref page) = removed {
			delete_page_images(device, &id, page);
		}
		reindex_pages_and_images(&mut store.value, device);
	}
	if let Err(error) = store.save() {
		store.value = backup;
		return Err(error);
	}
	if !reindex && let Some(page) = removed {
		delete_page_images(device, &id, &page);
	}
	store.value.stale = false;
	let profile = store.value.clone();
	finish_folder_removal(device, &profile, current.folder, old_page.as_ref(), removed_folders, &mut locks).await?;
	let target = profile.address_at(current.folder, new_index).unwrap();
	if target != current {
		locks.device_stores.select_address(device, &id, target)?;
	}
	if changed_page {
		show_transition(device, old_page.as_ref(), profile.page_at(target)).await;
	}
	emit_page_changed(device.to_owned(), id, new_index, current.folder, None);
	Ok(profile)
}

fn reordered_index(index: u8, from: u8, to: u8) -> u8 {
	if index == from {
		to
	} else if from < index && index <= to {
		index - 1
	} else if to <= index && index < from {
		index + 1
	} else {
		index
	}
}

#[command]
pub async fn create_page(device: String, profile_id: String, name: Option<String>, folder: Option<u32>) -> Result<Profile, Error> {
	Ok(edit_pages(&device, &profile_id, folder, PageEdit::Add(name)).await?)
}

#[command]
pub async fn delete_page(device: String, profile_id: String, page: u8, folder: Option<u32>, confirmed_folders: Option<Vec<u32>>) -> Result<Profile, Error> {
	Ok(edit_pages(&device, &profile_id, folder, PageEdit::Delete(page, confirmed_folders.unwrap_or_default())).await?)
}

#[command]
pub async fn rename_page(device: String, profile_id: String, page: u8, name: Option<String>, folder: Option<u32>) -> Result<Profile, Error> {
	Ok(edit_pages(&device, &profile_id, folder, PageEdit::Rename(page, name)).await?)
}

#[command]
pub async fn reorder_pages(device: String, profile_id: String, from_page: u8, to_page: u8, folder: Option<u32>) -> Result<Profile, Error> {
	Ok(edit_pages(&device, &profile_id, folder, PageEdit::Reorder(from_page, to_page)).await?)
}

fn folder_name(name: &str) -> Result<String, anyhow::Error> {
	let name = name.trim();
	if name.is_empty() || name.chars().count() > 80 {
		anyhow::bail!("folder name must contain 1 to 80 characters");
	}
	Ok(name.to_owned())
}

#[command]
pub async fn rename_folder(device: String, profile_id: String, folder: u32, name: String) -> Result<Profile, Error> {
	let mut locks = acquire_locks_mut().await;
	let name = folder_name(&name)?;
	let profile = update_profile(&device, &profile_id, &mut locks, |profile, _| {
		profile.folders.get_mut(&folder).ok_or_else(|| anyhow::anyhow!("folder not found"))?.name = name;
		Ok(profile.clone())
	})?;
	Ok(profile)
}

#[command]
pub async fn delete_folder(device: String, profile_id: String, folder: u32) -> Result<Profile, Error> {
	let mut locks = acquire_locks_mut().await;
	let (profile, current) = active_page(&device, &locks.profile_stores, &mut locks.device_stores)?;
	let old_page = profile.page_at(current).cloned();
	let (profile, folder_contents) = update_profile(&device, &profile_id, &mut locks, |profile, _| {
		if folder_keys::root_references(&profile.pages).contains(&folder) {
			anyhow::bail!("delete the folder key to remove its folder");
		}
		let folder_contents = profile.folders.remove(&folder).ok_or_else(|| anyhow::anyhow!("folder not found"))?;
		Ok((profile.clone(), folder_contents))
	})?;
	finish_folder_removal(&device, &profile, current.folder, old_page.as_ref(), vec![(folder, folder_contents)], &mut locks).await?;
	Ok(profile)
}

pub(super) async fn finish_folder_removal(
	device: &str,
	profile: &Profile,
	active_folder: Option<u32>,
	old_page: Option<&Page>,
	removed: Vec<(u32, Folder)>,
	locks: &mut LocksMut<'_>,
) -> Result<(), anyhow::Error> {
	let mut exit_folder = false;
	for (id, folder) in removed {
		exit_folder |= active_folder == Some(id);
		for page in &folder.pages {
			delete_page_images(device, &profile.id, page);
		}
	}
	if exit_folder {
		locks.device_stores.clear_folder_view(device);
		let root = locks.device_stores.get_selected_page(device, &profile.id, profile.pages.len())?;
		show_transition(device, old_page, profile.pages.get(root as usize)).await;
		emit_page_changed(device.to_owned(), profile.id.clone(), root, None, None);
	}
	Ok(())
}

#[command]
pub async fn delete_profile(device: String, profile: String) {
	let mut locks = acquire_locks_mut().await;
	locks.profile_stores.delete_profile(&device, &profile);
	let _ = locks.device_stores.remove_selected_page(&device, &profile);
}

#[command]
pub async fn rename_profile(device: String, old_id: String, new_id: String, retain: bool) -> Result<(), Error> {
	let mut locks = acquire_locks_mut().await;
	if !DEVICES.contains_key(&device) {
		return Err(Error::new(format!("device {device} not found")));
	}

	locks.profile_stores.rename_profile(&DEVICES.get(&device).unwrap(), &old_id, &new_id, retain).await?;
	locks.device_stores.rename_selected_page(&device, &old_id, &new_id, retain)?;

	Ok(())
}

pub async fn rerender_images(app: &AppHandle) -> Result<(), anyhow::Error> {
	let window = app.get_webview_window("main").unwrap();
	window.emit("rerender_images", ())?;
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn wrap_page_cycles_at_boundaries() {
		assert_eq!(wrap_page(2, 1, 3), 0);
		assert_eq!(wrap_page(0, -1, 3), 2);
		assert_eq!(wrap_page(1, 1, 3), 2);
		assert_eq!(wrap_page(0, 1, 1), 0);
	}

	#[test]
	fn native_page_actions_scope_to_folder_and_follow_stable_targets() {
		let mut profile = Profile {
			pages: vec![crate::shared::Page::default(); 2],
			folders: [(
				0,
				Folder {
					name: "OBS".to_owned(),
					next_page_id: 43,
					pages: [7, 42].map(|id| crate::shared::Page { id: Some(id), ..Default::default() }).to_vec(),
				},
			)]
			.into(),
			..Default::default()
		};
		let entry = profile.address_at(Some(0), 0).unwrap();
		let settings = serde_json::json!({"page": 1, "pageId": 42});
		let goto = "opendeck.gotopage";
		assert_eq!(native_page_target(goto, &settings, &profile, entry), Some(Ok(1)));
		assert_eq!(native_page_target("opendeck.prevpage", &settings, &profile, entry), Some(Ok(1)));
		profile.folders.get_mut(&0).unwrap().pages.swap(0, 1);
		assert_eq!(native_page_target(goto, &settings, &profile, entry), Some(Ok(0)));
		profile.folders.get_mut(&0).unwrap().pages.remove(0);
		assert_eq!(native_page_target(goto, &settings, &profile, entry), Some(Err(())));
		assert_eq!(native_page_target(goto, &settings, &profile, PageAddress::default()), Some(Ok(1)));
	}

	#[test]
	fn clamp_swipe_page_respects_threshold_and_clamps() {
		// Natural carousel: right-to-left (dx < 0) advances, left-to-right (dx > 0) goes back
		assert_eq!(clamp_swipe_page(0, (300, 50), (180, 55), 3), Some(1));
		assert_eq!(clamp_swipe_page(2, (300, 50), (180, 55), 3), None);
		assert_eq!(clamp_swipe_page(1, (180, 50), (300, 55), 3), Some(0));
		assert_eq!(clamp_swipe_page(0, (180, 50), (300, 55), 3), None);
		// Below 60px threshold or vertical swipe ignored
		assert_eq!(clamp_swipe_page(0, (200, 50), (150, 50), 3), None);
		assert_eq!(clamp_swipe_page(0, (200, 10), (120, 100), 3), None);
	}
}
