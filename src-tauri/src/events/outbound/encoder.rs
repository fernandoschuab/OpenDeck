use super::{Coordinates, send_to_plugin};

use crate::events::frontend::profiles::{Navigation, native_page_target, navigate, switch_existing_profile_locked, wrap_page};
use crate::profile_picker;
use crate::shared::ActionContext;
use crate::store::profiles::{acquire_locks_mut, active_page, get_instance_mut};
use dashmap::DashMap;
use std::sync::LazyLock;

use serde::Serialize;

static DIAL_DOWN_TARGETS: LazyLock<DashMap<(String, u8), ActionContext>> = LazyLock::new(DashMap::new);

pub fn clear_presses(device: &str) {
	DIAL_DOWN_TARGETS.retain(|(id, _), _| id != device);
	profile_picker::clear(device);
}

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
	let (profile, address) = active_page(device, &locks.profile_stores, &mut locks.device_stores)?;
	let context = ActionContext {
		device: device.to_owned(),
		profile: profile.id.clone(),
		page: address.page,
		folder: address.folder,
		controller: "Encoder".to_owned(),
		position: index,
		index: 0,
	};
	let page_count = profile.pages_in(address.folder).unwrap().len();
	let selected_page = profile.page_index(address).unwrap() as u8;
	let Some(instance) = get_instance_mut(&context, &mut locks).await? else { return Ok(()) };

	if profile_picker::is_picker(instance) {
		let settings = instance.settings.clone();
		let background = instance.states.get(instance.current_state as usize).map(|state| state.background_colour.clone()).unwrap_or_default();
		let image = profile_picker::rotate(&context, &settings, &background, &mut locks.device_stores, ticks)?;
		let result = super::devices::update_image((&context).into(), None, Some(image)).await;
		if result.is_err() {
			profile_picker::reset(&context);
		}
		return result;
	}

	if matches!(instance.action.uuid.as_str(), "opendeck.nextpage" | "opendeck.prevpage") {
		let delta = if ticks >= 0 { 1 } else { -1 };
		let target = wrap_page(selected_page, delta, page_count);
		drop(locks);
		navigate(device, Some((&context.profile, address)), Navigation::Page(target)).await?;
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
	let (profile, address) = active_page(device, &locks.profile_stores, &mut locks.device_stores)?;
	let context = ActionContext {
		device: device.to_owned(),
		profile: profile.id.clone(),
		page: address.page,
		folder: address.folder,
		controller: "Encoder".to_owned(),
		position: index,
		index: 0,
	};
	let key = (device.to_owned(), index);
	let down = event == "dialDown";
	if down {
		DIAL_DOWN_TARGETS.insert(key, context.clone());
	} else if DIAL_DOWN_TARGETS.remove(&key).is_none_or(|(_, pressed)| pressed != context) {
		return Ok(());
	}
	let _ = crate::frontend::instances::key_moved(crate::APP_HANDLE.get().unwrap(), (&context).into(), down).await;
	let instance = profile.page_at(address).and_then(|page| page.sliders.get(index as usize)).and_then(Option::as_ref);
	if let Some(instance) = instance.filter(|instance| profile_picker::is_picker(instance)) {
		if !down {
			let settings = instance.settings.clone();
			if let Some((target, highlight)) = profile_picker::confirm(&context, &settings, &mut locks.device_stores)? {
				switch_existing_profile_locked(&target, &highlight, &mut locks).await?;
			}
		}
		return Ok(());
	}
	if !down
		&& let Some(instance) = instance
		&& let Some(target) = native_page_target(&instance.action.uuid, &instance.settings, profile, address)
	{
		drop(locks);
		if let Ok(target) = target {
			navigate(device, Some((&context.profile, address)), Navigation::Page(target)).await?;
		}
		return Ok(());
	}
	let Some(instance) = get_instance_mut(&context, &mut locks).await? else { return Ok(()) };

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
	let (profile, address) = active_page(device, &locks.profile_stores, &mut locks.device_stores)?;
	let context = ActionContext {
		device: device.to_owned(),
		profile: profile.id.clone(),
		page: address.page,
		folder: address.folder,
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
