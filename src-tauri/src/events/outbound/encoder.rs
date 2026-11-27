use super::{Coordinates, send_to_plugin};

use crate::shared::ActionContext;
use crate::store::profiles::{acquire_locks_mut, get_instance_mut};

use serde::Serialize;

#[derive(Serialize)]
struct DialRotatePayload {
	controller: &'static str,
	settings: serde_json::Value,
	coordinates: Coordinates,
	ticks: i16,
	pressed: bool,
}

#[derive(Serialize)]
struct DialRotateEvent {
	event: &'static str,
	action: String,
	context: ActionContext,
	device: String,
	payload: DialRotatePayload,
}

pub async fn dial_rotate(device: &str, index: u8, ticks: i16) -> Result<(), anyhow::Error> {
	let mut locks = acquire_locks_mut().await;
	let selected_profile = locks.device_stores.get_selected_profile(device)?;
	let page_count = crate::shared::DEVICES
		.get(device)
		.and_then(|d| locks.profile_stores.get_profile_store(&d, &selected_profile).ok().map(|s| s.value.pages.len()))
		.unwrap_or(1);
	let selected_page = locks.device_stores.get_selected_page(device, &selected_profile, page_count)?;
	let context = ActionContext {
		device: device.to_owned(),
		profile: selected_profile.to_owned(),
		page: selected_page,
		controller: "Encoder".to_owned(),
		position: index,
		index: 0,
	};
	let Some(instance) = get_instance_mut(&context, &mut locks).await? else { return Ok(()) };

	if matches!(instance.action.uuid.as_str(), "opendeck.nextpage" | "opendeck.prevpage") {
		let delta = if ticks >= 0 { 1 } else { -1 };
		let target = crate::events::frontend::profiles::wrap_page(selected_page, delta, page_count);
		drop(locks);
		let _ = crate::events::frontend::profiles::switch_page(device, target).await;
		return Ok(());
	}

	send_to_plugin(
		&instance.action.plugin,
		&DialRotateEvent {
			event: "dialRotate",
			action: instance.action.uuid.clone(),
			context: instance.context.clone(),
			device: instance.context.device.clone(),
			payload: DialRotatePayload {
				controller: "Encoder",
				settings: instance.settings.clone(),
				coordinates: Coordinates { row: 0, column: index },
				ticks,
				pressed: false,
			},
		},
	)
	.await
}

#[derive(Serialize)]
struct DialPressPayload {
	controller: &'static str,
	settings: serde_json::Value,
	coordinates: Coordinates,
}

#[derive(Serialize)]
struct DialPressEvent {
	event: &'static str,
	action: String,
	context: ActionContext,
	device: String,
	payload: DialPressPayload,
}

pub async fn dial_press(device: &str, event: &'static str, index: u8) -> Result<(), anyhow::Error> {
	let mut locks = acquire_locks_mut().await;
	let selected_profile = locks.device_stores.get_selected_profile(device)?;
	let page_count = crate::shared::DEVICES
		.get(device)
		.and_then(|d| locks.profile_stores.get_profile_store(&d, &selected_profile).ok().map(|s| s.value.pages.len()))
		.unwrap_or(1);
	let selected_page = locks.device_stores.get_selected_page(device, &selected_profile, page_count)?;
	let context = ActionContext {
		device: device.to_owned(),
		profile: selected_profile.to_owned(),
		page: selected_page,
		controller: "Encoder".to_owned(),
		position: index,
		index: 0,
	};
	let Some(instance) = get_instance_mut(&context, &mut locks).await? else { return Ok(()) };
	let _ = crate::frontend::instances::key_moved(crate::APP_HANDLE.get().unwrap(), context.into(), event == "dialDown").await;

	if event == "dialUp" && matches!(instance.action.uuid.as_str(), "opendeck.nextpage" | "opendeck.prevpage" | "opendeck.gotopage") {
		let target = match instance.action.uuid.as_str() {
			"opendeck.nextpage" => Some(crate::events::frontend::profiles::wrap_page(selected_page, 1, page_count)),
			"opendeck.prevpage" => Some(crate::events::frontend::profiles::wrap_page(selected_page, -1, page_count)),
			"opendeck.gotopage" => {
				let p = instance.settings.get("page").and_then(|v| v.as_u64()).unwrap_or(0);
				if p < page_count as u64 { Some(p as u8) } else { None }
			}
			_ => None,
		};
		drop(locks);
		if let Some(target) = target {
			let _ = crate::events::frontend::profiles::switch_page(device, target).await;
		}
		return Ok(());
	}

	send_to_plugin(
		&instance.action.plugin,
		&DialPressEvent {
			event,
			action: instance.action.uuid.clone(),
			context: instance.context.clone(),
			device: instance.context.device.clone(),
			payload: DialPressPayload {
				controller: "Encoder",
				settings: instance.settings.clone(),
				coordinates: Coordinates { row: 0, column: index },
			},
		},
	)
	.await
}

#[derive(Serialize)]
#[allow(non_snake_case)]
struct TouchTapPayload {
	controller: &'static str,
	settings: serde_json::Value,
	coordinates: Coordinates,
	tapPos: (u16, u16),
	hold: bool,
}

#[derive(Serialize)]
struct TouchTapEvent {
	event: &'static str,
	action: String,
	context: ActionContext,
	device: String,
	payload: TouchTapPayload,
}

pub async fn touch_tap(device: &str, index: u8, x: u16, y: u16, hold: bool) -> Result<(), anyhow::Error> {
	let mut locks = acquire_locks_mut().await;
	let selected_profile = locks.device_stores.get_selected_profile(device)?;
	let page_count = crate::shared::DEVICES
		.get(device)
		.and_then(|d| locks.profile_stores.get_profile_store(&d, &selected_profile).ok().map(|s| s.value.pages.len()))
		.unwrap_or(1);
	let selected_page = locks.device_stores.get_selected_page(device, &selected_profile, page_count)?;
	let context = ActionContext {
		device: device.to_owned(),
		profile: selected_profile.to_owned(),
		page: selected_page,
		controller: "Encoder".to_owned(),
		position: index,
		index: 0,
	};
	let Some(instance) = get_instance_mut(&context, &mut locks).await? else { return Ok(()) };

	send_to_plugin(
		&instance.action.plugin,
		&TouchTapEvent {
			event: "touchTap",
			action: instance.action.uuid.clone(),
			context: instance.context.clone(),
			device: instance.context.device.clone(),
			payload: TouchTapPayload {
				controller: "Encoder",
				settings: instance.settings.clone(),
				coordinates: Coordinates { row: 0, column: index },
				tapPos: (x, y),
				hold,
			},
		},
	)
	.await
}
