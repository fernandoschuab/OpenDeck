use super::{GenericInstancePayload, send_to_plugin};

use crate::events::frontend::instances::{key_moved, update_state};
use crate::events::frontend::profiles::{Navigation, native_page_target, navigate};
use crate::shared::{ActionContext, Context, OPEN_FOLDER};
use crate::store::profiles::{acquire_locks, acquire_locks_mut, active_page, get_slot, get_slot_mut, mark_profile_stale};

use std::sync::LazyLock;
use std::time::Duration;

use dashmap::DashMap;
use serde::Serialize;
use tauri::Manager;
use tokio::time::Instant;

const APP_HOLD_DURATION: Duration = Duration::from_millis(800);

struct AppHold {
	started: Instant,
	desktop_entry: String,
	close_requested: bool,
}

struct KeyPress {
	context: Context,
	app_hold: Option<AppHold>,
}

static KEY_DOWN_TARGETS: LazyLock<DashMap<(String, u8), KeyPress>> = LazyLock::new(DashMap::new);

pub fn clear_presses(device: &str) {
	KEY_DOWN_TARGETS.retain(|(id, _), _| id != device);
}

pub fn cancel_app_hold(context: &ActionContext) {
	KEY_DOWN_TARGETS.remove_if(&(context.device.clone(), context.position), |_, press| press.app_hold.is_some() && press.context == context.into());
}

fn show_alert(context: ActionContext) {
	if let Some(window) = crate::APP_HANDLE.get().and_then(|app| app.get_webview_window("main")) {
		use tauri::Emitter;
		let _ = window.emit("show_alert", context);
	}
}

async fn request_app_close(context: ActionContext, desktop_entry: String) {
	if let Err(error) = crate::app_launcher::close_windows(&desktop_entry).await {
		log::warn!("Failed to close app windows: {error:#}");
		show_alert(context);
	}
}

async fn close_app_if_held(context: Context, started: Instant, desktop_entry: String) {
	tokio::time::sleep_until(started + APP_HOLD_DURATION).await;
	{
		let locks = acquire_locks().await;
		let Ok(Some(instance)) = get_slot(&context, &locks).await else { return };
		if crate::app_launcher::hold_target(instance) != Some(desktop_entry.as_str()) {
			return;
		}
		let Some(mut press) = KEY_DOWN_TARGETS.get_mut(&(context.device.clone(), context.position)) else {
			return;
		};
		let Some(hold) = press.app_hold.as_mut().filter(|hold| hold.started == started) else { return };
		hold.close_requested = true;
	}
	request_app_close(ActionContext::from_context(context, 0), desktop_entry).await;
}

#[derive(Serialize)]
struct KeyEvent {
	event: &'static str,
	action: String,
	context: ActionContext,
	device: String,
	payload: GenericInstancePayload,
}

pub async fn key_down(device: &str, key: u8) -> Result<(), anyhow::Error> {
	let mut locks = acquire_locks_mut().await;
	let (profile, address) = active_page(device, &locks.profile_stores, &mut locks.device_stores)?;
	let context = Context {
		device: device.to_owned(),
		profile: profile.id.clone(),
		page: address.page,
		folder: address.folder,
		controller: "Keypad".to_owned(),
		position: key,
	};

	let _ = key_moved(crate::APP_HANDLE.get().unwrap(), context.clone(), true).await;
	let press_key = (device.to_owned(), key);
	if KEY_DOWN_TARGETS.get(&press_key).is_some_and(|press| press.context == context && press.app_hold.is_some()) {
		return Ok(());
	}
	KEY_DOWN_TARGETS.insert(
		press_key.clone(),
		KeyPress {
			context: context.clone(),
			app_hold: None,
		},
	);
	if context.is_folder_back() {
		return Ok(());
	}

	let Some(instance) = get_slot_mut(&context, &mut locks).await? else { return Ok(()) };
	if let Some(desktop_entry) = crate::app_launcher::hold_target(instance).map(str::to_owned) {
		let started = Instant::now();
		KEY_DOWN_TARGETS.insert(
			press_key,
			KeyPress {
				context: context.clone(),
				app_hold: Some(AppHold {
					started,
					desktop_entry: desktop_entry.clone(),
					close_requested: false,
				}),
			},
		);
		tokio::spawn(close_app_if_held(context, started, desktop_entry));
		return Ok(());
	}
	if instance.action.uuid == "opendeck.multiaction" {
		let children = instance.children.clone().unwrap_or_default();
		let delays: Vec<u64> = instance
			.settings
			.get("delays")
			.and_then(|v| v.as_array())
			.map(|arr| arr.iter().filter_map(|v| v.as_u64()).collect())
			.unwrap_or_default();

		drop(locks);

		for (i, child) in children.iter().enumerate() {
			if matches!(child.action.uuid.as_str(), "opendeck.nextpage" | "opendeck.prevpage" | "opendeck.gotopage") {
				let mut locks = acquire_locks_mut().await;
				let (profile, current) = active_page(device, &locks.profile_stores, &mut locks.device_stores)?;
				if profile.id == context.profile && current.folder == context.folder {
					let target = native_page_target(&child.action.uuid, &child.settings, profile, current);
					drop(locks);
					match target {
						Some(Ok(target)) => {
							navigate(device, Some((&context.profile, current)), Navigation::Page(target)).await?;
						}
						Some(Err(())) => show_alert(child.context.clone()),
						None => {}
					}
				}
			} else {
				send_to_plugin(
					&child.action.plugin,
					&KeyEvent {
						event: "keyDown",
						action: child.action.uuid.clone(),
						context: child.context.clone(),
						device: child.context.device.clone(),
						payload: GenericInstancePayload::new(child),
					},
				)
				.await?;

				tokio::time::sleep(Duration::from_millis(100)).await;

				send_to_plugin(
					&child.action.plugin,
					&KeyEvent {
						event: "keyUp",
						action: child.action.uuid.clone(),
						context: child.context.clone(),
						device: child.context.device.clone(),
						payload: GenericInstancePayload::new(child),
					},
				)
				.await?;
			}

			let delay = delays.get(i).copied().unwrap_or(100);
			if delay > 0 {
				tokio::time::sleep(Duration::from_millis(delay)).await;
			}
		}

		let mut locks = acquire_locks_mut().await;

		if let Some(instance) = get_slot_mut(&context, &mut locks).await?
			&& let Some(children) = &mut instance.children
		{
			for child in &mut *children {
				if child.states.len() == 2 && !child.action.disable_automatic_states {
					child.current_state = (child.current_state + 1) % (child.states.len() as u16);
				}
			}

			for child in children.iter().map(|x| x.context.clone()).collect::<Vec<_>>() {
				let _ = update_state(crate::APP_HANDLE.get().unwrap(), child, &mut locks).await;
			}
		}

		mark_profile_stale(device, &mut locks).await?;
	} else if instance.action.uuid == "opendeck.toggleaction" {
		let children = instance.children.as_ref().unwrap();
		if children.is_empty() {
			return Ok(());
		}
		let child = &children[instance.current_state as usize];
		send_to_plugin(
			&child.action.plugin,
			&KeyEvent {
				event: "keyDown",
				action: child.action.uuid.clone(),
				context: child.context.clone(),
				device: child.context.device.clone(),
				payload: GenericInstancePayload::new(child),
			},
		)
		.await?;
	} else if instance.action.uuid != OPEN_FOLDER {
		send_to_plugin(
			&instance.action.plugin,
			&KeyEvent {
				event: "keyDown",
				action: instance.action.uuid.clone(),
				context: instance.context.clone(),
				device: instance.context.device.clone(),
				payload: GenericInstancePayload::new(instance),
			},
		)
		.await?;
	}

	Ok(())
}

pub async fn key_up(device: &str, key: u8) -> Result<(), anyhow::Error> {
	let released = Instant::now();
	let mut locks = acquire_locks_mut().await;
	let (profile, address) = active_page(device, &locks.profile_stores, &mut locks.device_stores)?;
	let context = Context {
		device: device.to_owned(),
		profile: profile.id.clone(),
		page: address.page,
		folder: address.folder,
		controller: "Keypad".to_owned(),
		position: key,
	};

	let _ = key_moved(crate::APP_HANDLE.get().unwrap(), context.clone(), false).await;
	let Some((_, press)) = KEY_DOWN_TARGETS.remove(&(device.to_owned(), key)) else {
		return Ok(());
	};
	if context != press.context {
		return Ok(());
	}

	if context.is_folder_back() {
		drop(locks);
		navigate(device, Some((&context.profile, address)), Navigation::Back).await?;
		return Ok(());
	}
	let slot = profile.page_at(address).and_then(|page| page.keys.get(key as usize)).and_then(Option::as_ref);
	let Some(snapshot) = slot else { return Ok(()) };
	if let Some(hold) = press.app_hold {
		if hold.close_requested || crate::app_launcher::hold_target(snapshot) != Some(hold.desktop_entry.as_str()) {
			return Ok(());
		}
		if released >= hold.started + APP_HOLD_DURATION {
			let context = snapshot.context.clone();
			drop(locks);
			tokio::spawn(request_app_close(context, hold.desktop_entry));
			return Ok(());
		}
		send_to_plugin(
			&snapshot.action.plugin,
			&KeyEvent {
				event: "keyDown",
				action: snapshot.action.uuid.clone(),
				context: snapshot.context.clone(),
				device: snapshot.context.device.clone(),
				payload: GenericInstancePayload::new(snapshot),
			},
		)
		.await?;
	}
	if snapshot.action.uuid == OPEN_FOLDER {
		let target = snapshot
			.settings
			.get("folder")
			.and_then(serde_json::Value::as_u64)
			.and_then(|id| u32::try_from(id).ok())
			.filter(|id| profile.folders.contains_key(id));
		if let Some(folder) = target {
			drop(locks);
			navigate(device, Some((&context.profile, address)), Navigation::Folder(folder)).await?;
		} else {
			show_alert(snapshot.context.clone());
		}
		return Ok(());
	}
	let native_instance = if snapshot.action.uuid == "opendeck.toggleaction" {
		snapshot.children.as_ref().and_then(|children| children.get(snapshot.current_state as usize))
	} else {
		Some(snapshot)
	};
	let pending_page_switch =
		native_instance.and_then(|instance| native_page_target(&instance.action.uuid, &instance.settings, profile, address).map(|target| target.map_err(|()| instance.context.clone())));

	let slot = get_slot_mut(&context, &mut locks).await?;
	let Some(instance) = slot else { return Ok(()) };

	let instance_context = instance.context.clone();

	if instance.action.uuid == "opendeck.toggleaction" {
		let index = instance.current_state as usize;
		let children = instance.children.as_ref().unwrap();
		if children.is_empty() {
			return Ok(());
		}
		let child = &children[index];
		if pending_page_switch.is_none() {
			send_to_plugin(
				&child.action.plugin,
				&KeyEvent {
					event: "keyUp",
					action: child.action.uuid.clone(),
					context: child.context.clone(),
					device: child.context.device.clone(),
					payload: GenericInstancePayload::new(child),
				},
			)
			.await?;
		}
		instance.current_state = ((index + 1) % instance.children.as_ref().unwrap().len()) as u16;
	} else if instance.action.uuid != "opendeck.multiaction" && pending_page_switch.is_none() {
		if instance.states.len() == 2 && !instance.action.disable_automatic_states {
			instance.current_state = (instance.current_state + 1) % (instance.states.len() as u16);
		}
		send_to_plugin(
			&instance.action.plugin,
			&KeyEvent {
				event: "keyUp",
				action: instance.action.uuid.clone(),
				context: instance.context.clone(),
				device: instance.context.device.clone(),
				payload: GenericInstancePayload::new(instance),
			},
		)
		.await?;
	}

	let _ = update_state(crate::APP_HANDLE.get().unwrap(), instance_context, &mut locks).await;
	mark_profile_stale(device, &mut locks).await?;
	drop(locks);

	if let Some(result) = pending_page_switch {
		match result {
			Ok(target) => {
				navigate(device, Some((&context.profile, address)), Navigation::Page(target)).await?;
			}
			Err(context) => show_alert(context),
		}
	}
	Ok(())
}
