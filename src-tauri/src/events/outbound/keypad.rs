use super::{GenericInstancePayload, send_to_plugin};

use crate::events::frontend::instances::{key_moved, update_state};
use crate::shared::{ActionContext, Context};
use crate::store::profiles::{acquire_locks_mut, get_slot_mut, mark_profile_stale};

use std::sync::LazyLock;
use std::time::Duration;

use dashmap::DashMap;
use serde::Serialize;
use tauri::Manager;

static KEY_DOWN_TARGETS: LazyLock<DashMap<(String, u8), Context>> = LazyLock::new(DashMap::new);

fn resolve_native_page_target(uuid: &str, settings: &serde_json::Value, current_page: u8, page_count: usize) -> Option<Result<u8, ()>> {
	match uuid {
		"opendeck.nextpage" => Some(Ok(crate::events::frontend::profiles::wrap_page(current_page, 1, page_count))),
		"opendeck.prevpage" => Some(Ok(crate::events::frontend::profiles::wrap_page(current_page, -1, page_count))),
		"opendeck.gotopage" => {
			let target = settings.get("page").and_then(|v| v.as_u64()).unwrap_or(0);
			if target < page_count as u64 {
				Some(Ok(target as u8))
			} else {
				Some(Err(()))
			}
		}
		_ => None,
	}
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
	let selected_profile = locks.device_stores.get_selected_profile(device)?;
	let page_count = crate::shared::DEVICES
		.get(device)
		.and_then(|d| locks.profile_stores.get_profile_store(&d, &selected_profile).ok().map(|s| s.value.pages.len()))
		.unwrap_or(1);
	let selected_page = locks.device_stores.get_selected_page(device, &selected_profile, page_count)?;
	let context = Context {
		device: device.to_owned(),
		profile: selected_profile.to_owned(),
		page: selected_page,
		controller: "Keypad".to_owned(),
		position: key,
	};

	let _ = key_moved(crate::APP_HANDLE.get().unwrap(), context.clone(), true).await;
	KEY_DOWN_TARGETS.insert((device.to_owned(), key), context.clone());

	let Some(instance) = get_slot_mut(&context, &mut locks).await? else { return Ok(()) };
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
				let page_count = crate::shared::DEVICES
					.get(device)
					.and_then(|d| locks.profile_stores.get_profile_store(&d, &selected_profile).ok().map(|s| s.value.pages.len()))
					.unwrap_or(1);
				let current_page = locks.device_stores.get_selected_page(device, &selected_profile, page_count).unwrap_or(0);
				drop(locks);
				match resolve_native_page_target(&child.action.uuid, &child.settings, current_page, page_count) {
					Some(Ok(target)) => {
						let _ = crate::events::frontend::profiles::switch_page(device, target).await;
					}
					Some(Err(())) => {
						if let Some(window) = crate::APP_HANDLE.get().and_then(|a| a.get_webview_window("main")) {
							use tauri::Emitter;
							let _ = window.emit("show_alert", child.context.clone());
						}
					}
					None => {}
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
	} else {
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
	let mut locks = acquire_locks_mut().await;
	let selected_profile = locks.device_stores.get_selected_profile(device)?;
	let page_count = crate::shared::DEVICES
		.get(device)
		.and_then(|d| locks.profile_stores.get_profile_store(&d, &selected_profile).ok().map(|s| s.value.pages.len()))
		.unwrap_or(1);
	let selected_page = locks.device_stores.get_selected_page(device, &selected_profile, page_count)?;
	let context = Context {
		device: device.to_owned(),
		profile: selected_profile.to_owned(),
		page: selected_page,
		controller: "Keypad".to_owned(),
		position: key,
	};

	let _ = key_moved(crate::APP_HANDLE.get().unwrap(), context.clone(), false).await;
	let Some((_, expected_context)) = KEY_DOWN_TARGETS.remove(&(device.to_owned(), key)) else {
		return Ok(());
	};
	if context != expected_context {
		return Ok(());
	}

	let slot = get_slot_mut(&context, &mut locks).await?;
	let Some(instance) = slot else { return Ok(()) };

	let mut pending_page_switch: Option<Result<u8, ActionContext>> = None;
	let instance_context = instance.context.clone();

	if instance.action.uuid == "opendeck.toggleaction" {
		let index = instance.current_state as usize;
		let children = instance.children.as_ref().unwrap();
		if children.is_empty() {
			return Ok(());
		}
		let child = &children[index];
		if let Some(res) = resolve_native_page_target(&child.action.uuid, &child.settings, selected_page, page_count) {
			pending_page_switch = Some(res.map_err(|_| child.context.clone()));
		} else {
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
	} else if instance.action.uuid != "opendeck.multiaction" {
		if let Some(res) = resolve_native_page_target(&instance.action.uuid, &instance.settings, selected_page, page_count) {
			pending_page_switch = Some(res.map_err(|_| instance.context.clone()));
		} else {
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
	};

	let _ = update_state(crate::APP_HANDLE.get().unwrap(), instance_context, &mut locks).await;
	mark_profile_stale(device, &mut locks).await?;
	drop(locks);

	if let Some(result) = pending_page_switch {
		match result {
			Ok(target) => {
				let _ = crate::events::frontend::profiles::switch_page(device, target).await;
			}
			Err(alert_ctx) => {
				if let Some(window) = crate::APP_HANDLE.get().and_then(|a| {
					use tauri::Manager;
					a.get_webview_window("main")
				}) {
					use tauri::Emitter;
					let _ = window.emit("show_alert", alert_ctx);
				}
			}
		}
	}

	Ok(())
}
