use super::Error;

use crate::shared::{DEVICES, MAX_PAGES, Profile};
use crate::store::profiles::{acquire_locks_mut, delete_page_images, get_device_profiles, new_empty_page, reindex_pages_and_images, save_profile_now};

use tauri::{AppHandle, Emitter, Manager, command};

#[derive(Clone, serde::Serialize)]
pub struct PageChangedEvent {
	pub device: String,
	pub profile: String,
	pub page: u8,
}

pub fn emit_page_changed(device: String, profile: String, page: u8) {
	if let Some(app) = crate::APP_HANDLE.get()
		&& let Some(window) = app.get_webview_window("main")
	{
		let _ = window.emit("page_changed", PageChangedEvent { device, profile, page });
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
	let target = if dx < 0 {
		current.saturating_add(1).min(max_page)
	} else {
		current.saturating_sub(1)
	};
	(target != current).then_some(target)
}

pub async fn emit_page_visibility(page: &crate::shared::Page, appear: bool) {
	for instance in page
		.keys
		.iter()
		.flatten()
		.chain(page.sliders.iter().flatten())
		.chain(page.infobars.iter().flatten())
	{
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

pub async fn switch_page(device: &str, target_page: u8) -> Result<u8, anyhow::Error> {
	let mut locks = acquire_locks_mut().await;
	if !DEVICES.contains_key(device) {
		anyhow::bail!("device {device} not found");
	}
	if let Err(error) = save_profile_now(device, &mut locks).await {
		log::error!("Failed to save profile for device {device}: {error}");
	}

	let selected_profile = locks.device_stores.get_selected_profile(device)?;
	let dev_info = DEVICES.get(device).unwrap().clone();
	let store = locks.profile_stores.get_profile_store(&dev_info, &selected_profile)?;
	let page_count = store.value.pages.len();
	if target_page as usize >= page_count {
		anyhow::bail!("page index {target_page} out of bounds");
	}
	let current_page = locks.device_stores.get_selected_page(device, &selected_profile, page_count)?;
	if current_page == target_page {
		return Ok(current_page);
	}

	if let Some(old_page) = store.value.pages.get(current_page as usize) {
		emit_page_visibility(old_page, false).await;
	}
	let _ = crate::events::outbound::devices::clear_screen(device.to_owned()).await;

	locks.device_stores.set_selected_page(device, &selected_profile, target_page)?;
	let store = locks.profile_stores.get_profile_store(&dev_info, &selected_profile)?;
	if let Some(new_page) = store.value.pages.get(target_page as usize) {
		emit_page_visibility(new_page, true).await;
	}

	drop(locks);
	emit_page_changed(device.to_owned(), selected_profile, target_page);
	Ok(target_page)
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

#[allow(clippy::flat_map_identity)]
#[command]
pub async fn set_selected_profile(device: String, id: String) -> Result<(), Error> {
	let mut locks = acquire_locks_mut().await;
	if !DEVICES.contains_key(&device) {
		return Err(Error::new(format!("device {device} not found")));
	}

	// If a profile save is pending for this device, save it immediately to prevent losing profile data
	if let Err(error) = save_profile_now(&device, &mut locks).await {
		log::error!("Failed to save profile for device {device}: {error}");
	}

	let selected_profile = locks.device_stores.get_selected_profile(&device)?;

	if selected_profile != id {
		let old_page_count = locks.profile_stores.get_profile_store(&DEVICES.get(&device).unwrap(), &selected_profile)?.value.pages.len();
		let old_page_idx = locks.device_stores.get_selected_page(&device, &selected_profile, old_page_count)? as usize;
		let old_profile = &locks.profile_stores.get_profile_store(&DEVICES.get(&device).unwrap(), &selected_profile)?.value;
		if let Some(old_page) = old_profile.pages.get(old_page_idx) {
			for instance in old_page
				.keys
				.iter()
				.flatten()
				.chain(old_page.sliders.iter().flatten())
				.chain(old_page.infobars.iter().flatten())
			{
				if !matches!(instance.action.uuid.as_str(), "opendeck.multiaction" | "opendeck.toggleaction") {
					let _ = crate::events::outbound::will_appear::will_disappear(instance, false).await;
				} else if let Some(children) = instance.children.as_ref() {
					for child in children {
						let _ = crate::events::outbound::will_appear::will_disappear(child, false).await;
					}
				}
			}
		}
		let _ = crate::events::outbound::devices::clear_screen(device.clone()).await;
	}

	// We must use the mutable version of get_profile_store in order to create the store if it does not exist.
	let new_page_count = {
		let store = locks.profile_stores.get_profile_store_mut(&DEVICES.get(&device).unwrap(), &id).await?;
		store.save()?;
		store.value.pages.len()
	};
	let new_page_idx = locks.device_stores.get_selected_page(&device, &id, new_page_count)? as usize;
	let store = locks.profile_stores.get_profile_store(&DEVICES.get(&device).unwrap(), &id)?;
	if let Some(new_page) = store.value.pages.get(new_page_idx) {
		for instance in new_page
			.keys
			.iter()
			.flatten()
			.chain(new_page.sliders.iter().flatten())
			.chain(new_page.infobars.iter().flatten())
		{
			if !matches!(instance.action.uuid.as_str(), "opendeck.multiaction" | "opendeck.toggleaction") {
				let _ = crate::events::outbound::will_appear::will_appear(instance).await;
			} else if let Some(children) = instance.children.as_ref() {
				for child in children {
					let _ = crate::events::outbound::will_appear::will_appear(child).await;
				}
			}
		}
	}

	locks.device_stores.set_selected_profile(&device, id.clone())?;
	drop(locks);
	emit_page_changed(device, id, new_page_idx as u8);

	Ok(())
}

#[command]
pub async fn get_selected_page(device: String) -> Result<u8, Error> {
	let mut locks = acquire_locks_mut().await;
	if !DEVICES.contains_key(&device) {
		return Err(Error::new(format!("device {device} not found")));
	}
	let selected_profile = locks.device_stores.get_selected_profile(&device)?;
	let page_count = locks.profile_stores.get_profile_store(&DEVICES.get(&device).unwrap(), &selected_profile)?.value.pages.len();
	Ok(locks.device_stores.get_selected_page(&device, &selected_profile, page_count)?)
}

#[command]
pub async fn set_selected_page(device: String, page: u8) -> Result<u8, Error> {
	Ok(switch_page(&device, page).await?)
}

#[command]
pub async fn create_page(device: String, name: Option<String>) -> Result<Profile, Error> {
	let mut locks = acquire_locks_mut().await;
	let Some(dev_entry) = DEVICES.get(&device) else {
		return Err(Error::new(format!("device {device} not found")));
	};
	let dev_info = dev_entry.clone();
	drop(dev_entry);

	let selected_profile = locks.device_stores.get_selected_profile(&device)?;
	let old_page_count = locks.profile_stores.get_profile_store(&dev_info, &selected_profile)?.value.pages.len();
	if old_page_count >= MAX_PAGES {
		return Err(Error::new(format!("maximum of {MAX_PAGES} pages reached")));
	}
	let old_page = locks.device_stores.get_selected_page(&device, &selected_profile, old_page_count)?;

	let new_page_idx = {
		let store = locks.profile_stores.get_profile_store_mut(&dev_info, &selected_profile).await?;
		if let Some(prev) = store.value.pages.get(old_page as usize) {
			emit_page_visibility(prev, false).await;
		}
		store.value.pages.push(new_empty_page(&dev_info, name));
		store.save()?;
		(store.value.pages.len() - 1) as u8
	};
	let _ = crate::events::outbound::devices::clear_screen(device.clone()).await;
	locks.device_stores.set_selected_page(&device, &selected_profile, new_page_idx)?;
	let result = locks.profile_stores.get_profile_store(&dev_info, &selected_profile)?.value.clone();
	drop(locks);
	emit_page_changed(device, selected_profile, new_page_idx);
	Ok(result)
}

#[command]
pub async fn delete_page(device: String, page: u8) -> Result<Profile, Error> {
	let mut locks = acquire_locks_mut().await;
	let Some(dev_entry) = DEVICES.get(&device) else {
		return Err(Error::new(format!("device {device} not found")));
	};
	let dev_info = dev_entry.clone();
	drop(dev_entry);

	let selected_profile = locks.device_stores.get_selected_profile(&device)?;
	let old_page_count = locks.profile_stores.get_profile_store(&dev_info, &selected_profile)?.value.pages.len();
	if old_page_count <= 1 {
		return Err(Error::new("cannot delete the only remaining page".to_owned()));
	}
	if page as usize >= old_page_count {
		return Err(Error::new(format!("page index {page} out of bounds")));
	}

	let active_page = locks.device_stores.get_selected_page(&device, &selected_profile, old_page_count)?;
	if active_page == page {
		let store = locks.profile_stores.get_profile_store(&dev_info, &selected_profile)?;
		if let Some(p) = store.value.pages.get(active_page as usize) {
			emit_page_visibility(p, false).await;
		}
		let _ = crate::events::outbound::devices::clear_screen(device.clone()).await;
	}

	let removed_page = {
		let store = locks.profile_stores.get_profile_store_mut_existing(&dev_info, &selected_profile)?;
		let removed = store.value.pages.remove(page as usize);
		delete_page_images(&device, &selected_profile, &removed);
		reindex_pages_and_images(&mut store.value, &device);
		store.save()?;
		removed
	};
	let _ = removed_page;

	let new_active = if active_page == page {
		page.min((old_page_count - 2) as u8)
	} else if active_page > page {
		active_page - 1
	} else {
		active_page
	};
	locks.device_stores.set_selected_page(&device, &selected_profile, new_active)?;

	let store = locks.profile_stores.get_profile_store(&dev_info, &selected_profile)?;
	if active_page == page
		&& let Some(p) = store.value.pages.get(new_active as usize)
	{
		emit_page_visibility(p, true).await;
	}
	let result = store.value.clone();
	drop(locks);
	emit_page_changed(device, selected_profile, new_active);
	Ok(result)
}

#[command]
pub async fn rename_page(device: String, page: u8, name: Option<String>) -> Result<Profile, Error> {
	let mut locks = acquire_locks_mut().await;
	let Some(dev_entry) = DEVICES.get(&device) else {
		return Err(Error::new(format!("device {device} not found")));
	};
	let dev_info = dev_entry.clone();
	drop(dev_entry);

	let selected_profile = locks.device_stores.get_selected_profile(&device)?;
	let store = locks.profile_stores.get_profile_store_mut_existing(&dev_info, &selected_profile)?;
	let Some(target) = store.value.pages.get_mut(page as usize) else {
		return Err(Error::new(format!("page index {page} out of bounds")));
	};
	target.name = name.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty());
	store.save()?;
	Ok(store.value.clone())
}

#[command]
#[allow(non_snake_case)]
pub async fn reorder_pages(device: String, fromPage: u8, toPage: u8) -> Result<Profile, Error> {
	let mut locks = acquire_locks_mut().await;
	let Some(dev_entry) = DEVICES.get(&device) else {
		return Err(Error::new(format!("device {device} not found")));
	};
	let dev_info = dev_entry.clone();
	drop(dev_entry);

	let selected_profile = locks.device_stores.get_selected_profile(&device)?;
	let page_count = locks.profile_stores.get_profile_store(&dev_info, &selected_profile)?.value.pages.len();
	if fromPage as usize >= page_count || toPage as usize >= page_count {
		return Err(Error::new("page index out of bounds".to_owned()));
	}

	let active_page = locks.device_stores.get_selected_page(&device, &selected_profile, page_count)?;
	if fromPage != toPage {
		let store = locks.profile_stores.get_profile_store_mut_existing(&dev_info, &selected_profile)?;
		let moved = store.value.pages.remove(fromPage as usize);
		store.value.pages.insert(toPage as usize, moved);
		reindex_pages_and_images(&mut store.value, &device);
		store.save()?;
	}

	let new_active = if active_page == fromPage {
		toPage
	} else if fromPage < active_page && active_page <= toPage {
		active_page - 1
	} else if toPage <= active_page && active_page < fromPage {
		active_page + 1
	} else {
		active_page
	};
	locks.device_stores.set_selected_page(&device, &selected_profile, new_active)?;

	let result = locks.profile_stores.get_profile_store(&dev_info, &selected_profile)?.value.clone();
	drop(locks);
	emit_page_changed(device, selected_profile, new_active);
	Ok(result)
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
