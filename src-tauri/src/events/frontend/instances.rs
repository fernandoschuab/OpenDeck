use super::{
	Error,
	folder_keys::{self, InstanceEdit},
};

use crate::shared::{Action, ActionContext, ActionInstance, ActionState, Context, config_dir};
use crate::store::profiles::{LocksMut, acquire_locks, acquire_locks_mut, active_page, get_instance_mut, get_slot, get_slot_mut, save_profile_now};

use tauri::{AppHandle, Emitter, Manager, command};
use tokio::fs::remove_dir_all;

pub(crate) fn is_active_context(context: &Context, locks: &mut LocksMut<'_>) -> bool {
	active_page(&context.device, &locks.profile_stores, &mut locks.device_stores).is_ok_and(|(profile, address)| profile.id == context.profile && address == context.address())
}

#[command]
pub async fn create_instance(app: AppHandle, mut action: Action, context: Context, folder_name: Option<String>) -> Result<Option<InstanceEdit>, Error> {
	if !action.controllers.contains(&context.controller) || (context.folder.is_some() && action.uuid == crate::shared::OPEN_FOLDER) {
		return Ok(None);
	}

	if context.controller == "Encoder" {
		let _ = crate::shared::initialise_encoder_layout(&mut action, None);
	}

	let mut locks = acquire_locks_mut().await;
	if action.uuid == crate::shared::OPEN_FOLDER {
		return Ok(Some(folder_keys::create(&mut locks, context, action, folder_name.as_deref())?));
	}
	let visible = is_active_context(&context, &mut locks);
	let slot = get_slot_mut(&context, &mut locks).await?;

	if let Some(parent) = slot {
		let Some(children) = &mut parent.children else { return Ok(None) };
		let index = match children.last() {
			None => 1,
			Some(instance) => instance.context.index + 1,
		};

		let instance = ActionInstance {
			action: action.clone(),
			context: ActionContext::from_context(context.clone(), index),
			states: action.states.clone(),
			current_state: 0,
			settings: serde_json::Value::Object(serde_json::Map::new()),
			close_app_on_hold: false,
			show_app_running: false,
			children: None,
		};
		children.push(instance.clone());

		if parent.action.uuid == "opendeck.toggleaction" && parent.states.len() < children.len() {
			parent.states.push(crate::shared::ActionState {
				image: "opendeck/toggle-action.png".to_owned(),
				..Default::default()
			});
			let _ = update_state(&app, parent.context.clone(), &mut locks).await;
		}

		save_profile_now(&context.device, &mut locks).await?;
		drop(locks);
		if visible {
			let _ = crate::events::outbound::will_appear::will_appear(&instance).await;
		}

		let locks = acquire_locks().await;
		let slot = get_slot(&context, &locks).await?.clone();
		Ok(slot.map(Into::into))
	} else {
		let instance = ActionInstance {
			action: action.clone(),
			context: ActionContext::from_context(context.clone(), 0),
			states: action.states.clone(),
			current_state: 0,
			settings: serde_json::Value::Object(serde_json::Map::new()),
			close_app_on_hold: false,
			show_app_running: false,
			children: if matches!(action.uuid.as_str(), "opendeck.multiaction" | "opendeck.toggleaction") {
				Some(vec![])
			} else {
				None
			},
		};

		crate::profile_picker::reset(&instance.context);
		*slot = Some(instance.clone());
		let slot = slot.clone();

		save_profile_now(&context.device, &mut locks).await?;
		if visible {
			let _ = crate::events::outbound::will_appear::will_appear(&instance).await;
		}

		Ok(slot.map(Into::into))
	}
}

fn instance_images_dir(context: &ActionContext) -> std::path::PathBuf {
	config_dir()
		.join("images")
		.join(&context.device)
		.join(&context.profile)
		.join(format!("{}.{}.{}.{}", context.address(), context.controller, context.position, context.index))
}

fn reset_page_target(instance: &mut ActionInstance) {
	if instance.action.uuid == "opendeck.gotopage"
		&& let Some(settings) = instance.settings.as_object_mut()
	{
		settings.remove("page");
		settings.remove("pageId");
	}
	if let Some(children) = &mut instance.children {
		for child in children {
			reset_page_target(child);
		}
	}
}

#[command]
pub async fn move_instance(source: Context, destination: Context, retain: bool) -> Result<Option<InstanceEdit>, Error> {
	if source.controller != destination.controller {
		return Ok(None);
	}

	let mut locks = acquire_locks_mut().await;
	if get_slot_mut(&destination, &mut locks).await?.is_some() {
		return Ok(None);
	}
	let source_visible = is_active_context(&source, &mut locks);
	let destination_visible = is_active_context(&destination, &mut locks);
	let src = get_slot_mut(&source, &mut locks).await?;

	let Some(mut new) = src.clone() else {
		return Ok(None);
	};
	if new.action.uuid == crate::shared::OPEN_FOLDER {
		if destination.folder.is_some() || source.profile != destination.profile || source.device != destination.device {
			return Ok(None);
		}
		let previous = new.clone();
		let edit = folder_keys::move_or_copy(&mut locks, new, &source, &destination, retain)?;
		if !retain {
			let _ = crate::events::outbound::will_appear::will_disappear(&previous, source_visible).await;
		}
		return Ok(Some(edit));
	}
	let moves_to_another_page_set = source.folder != destination.folder || (source.folder.is_some() && (source.profile != destination.profile || source.device != destination.device));
	if moves_to_another_page_set {
		reset_page_target(&mut new);
	}
	new.context = ActionContext::from_context(destination.clone(), 0);
	if let Some(children) = &mut new.children {
		for (index, instance) in children.iter_mut().enumerate() {
			instance.context = ActionContext::from_context(destination.clone(), index as u16 + 1);
			for (i, state) in instance.states.iter_mut().enumerate() {
				if !instance.action.states[i].image.is_empty() {
					state.image = instance.action.states[i].image.clone();
				} else {
					state.image = instance.action.icon.clone();
				}
			}
		}
	}

	let old_dir = instance_images_dir(&src.as_ref().unwrap().context);
	let new_dir = instance_images_dir(&new.context);
	let _ = tokio::fs::create_dir_all(&new_dir).await;
	if let Ok(files) = old_dir.read_dir() {
		for file in files.flatten() {
			let _ = tokio::fs::copy(file.path(), new_dir.join(file.file_name())).await;
		}
	}
	for state in new.states.iter_mut() {
		let path = std::path::Path::new(&state.image);
		if path.starts_with(&old_dir) {
			state.image = new_dir.join(path.strip_prefix(&old_dir).unwrap()).to_string_lossy().into_owned();
		}

		if let Some(image_override) = state.image_override.as_mut() {
			let override_path = std::path::Path::new(image_override);
			if override_path.starts_with(&old_dir) {
				*image_override = new_dir.join(override_path.strip_prefix(&old_dir).unwrap()).to_string_lossy().into_owned();
			}
		}
	}

	crate::profile_picker::reset(&new.context);
	let dst = get_slot_mut(&destination, &mut locks).await?;
	*dst = Some(new.clone());

	if !retain {
		let src = get_slot_mut(&source, &mut locks).await?;
		if let Some(old) = src {
			crate::profile_picker::reset(&old.context);
			let _ = crate::events::outbound::will_appear::will_disappear(old, source_visible).await;
			if let Some(children) = &old.children {
				for child in children {
					let _ = remove_dir_all(instance_images_dir(&child.context)).await;
				}
			}
			let _ = remove_dir_all(instance_images_dir(&old.context)).await;
		}
		*src = None;
	}

	if destination_visible {
		let _ = crate::events::outbound::will_appear::will_appear(&new).await;
	}

	save_profile_now(&destination.device, &mut locks).await?;

	Ok(Some(new.into()))
}

#[derive(serde::Deserialize)]
pub struct ExpectedFolderKey {
	folder: Option<u32>,
}

#[command]
pub async fn remove_instance(context: ActionContext, confirmed_folders: Option<Vec<u32>>, expected_folder_key: Option<ExpectedFolderKey>) -> Result<Option<u32>, Error> {
	let mut locks = acquire_locks_mut().await;
	let visible = is_active_context(&(&context).into(), &mut locks);
	let slot = get_slot_mut(&(&context).into(), &mut locks).await?;
	let Some(instance) = slot else {
		return Ok(None);
	};

	if let Some(expected) = expected_folder_key
		&& (instance.context != context || instance.action.uuid != crate::shared::OPEN_FOLDER || folder_keys::folder_id(instance) != expected.folder)
	{
		return Err(Error::new("the folder key changed before deletion".to_owned()));
	}

	if instance.context == context && instance.action.uuid == crate::shared::OPEN_FOLDER {
		let instance = instance.clone();
		return Ok(folder_keys::remove(&mut locks, instance, confirmed_folders.as_deref().unwrap_or_default()).await?);
	}

	if instance.context == context {
		crate::profile_picker::reset(&context);
		let _ = crate::events::outbound::will_appear::will_disappear(instance, visible).await;
		if let Some(children) = &instance.children {
			for child in children {
				let _ = crate::events::outbound::will_appear::will_disappear(child, visible).await;
				let _ = remove_dir_all(instance_images_dir(&child.context)).await;
			}
		}
		let _ = remove_dir_all(instance_images_dir(&instance.context)).await;
		*slot = None;
	} else {
		let children = instance.children.as_mut().unwrap();
		for (index, child) in children.iter().enumerate() {
			if child.context == context {
				let _ = crate::events::outbound::will_appear::will_disappear(child, visible).await;
				let _ = remove_dir_all(instance_images_dir(&child.context)).await;
				children.remove(index);

				if instance.action.uuid == "opendeck.multiaction"
					&& let Some(settings) = instance.settings.as_object_mut()
					&& let Some(delays) = settings.get_mut("delays").and_then(|v| v.as_array_mut())
				{
					if index == 0 {
						if !delays.is_empty() {
							delays.remove(0);
						}
					} else if index - 1 < delays.len() {
						delays.remove(index - 1);
					}
				}

				break;
			}
		}
		if instance.action.uuid == "opendeck.toggleaction" {
			if instance.current_state as usize >= children.len() {
				instance.current_state = if children.is_empty() { 0 } else { children.len() as u16 - 1 };
			}
			if !children.is_empty() {
				instance.states.pop();
				let _ = update_state(crate::APP_HANDLE.get().unwrap(), instance.context.clone(), &mut locks).await;
			}
		}
	}

	save_profile_now(&context.device, &mut locks).await?;

	Ok(None)
}

#[derive(Clone, serde::Serialize)]
struct UpdateStateEvent {
	context: ActionContext,
	contents: Option<ActionInstance>,
}

pub async fn update_state(app: &AppHandle, context: ActionContext, locks: &mut LocksMut<'_>) -> Result<(), anyhow::Error> {
	let window = app.get_webview_window("main").unwrap();
	window.emit(
		"update_state",
		UpdateStateEvent {
			contents: get_instance_mut(&context, locks).await?.cloned(),
			context,
		},
	)?;
	Ok(())
}

#[command]
pub async fn set_state(context: ActionContext, index: u16, state: ActionState) -> Result<(), Error> {
	let mut locks = acquire_locks_mut().await;
	let reference = get_instance_mut(&context, &mut locks).await?.unwrap();
	reference.states[index as usize] = state;
	let clone = reference.clone();
	save_profile_now(&context.device, &mut locks).await?;
	crate::events::outbound::states::title_parameters_did_change(&clone, index).await?;
	Ok(())
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColourTarget {
	Icon,
	Background,
	Text,
	Stroke,
}

fn colour_value(colour: Option<String>, target: &ColourTarget) -> Result<Option<String>, anyhow::Error> {
	colour
		.map(|colour| {
			let hex = colour
				.strip_prefix('#')
				.filter(|hex| (hex.len() == 6 || (hex.len() == 8 && matches!(target, ColourTarget::Background))) && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))
				.ok_or_else(|| anyhow::anyhow!("invalid RGB colour"))?;
			Ok(format!("#{}", hex.to_ascii_uppercase()))
		})
		.transpose()
}

#[command]
pub async fn set_action_colour(context: ActionContext, index: u16, target: ColourTarget, colour: Option<String>) -> Result<ActionState, Error> {
	let colour = colour_value(colour, &target)?;
	let mut locks = acquire_locks_mut().await;
	if !is_active_context(&(&context).into(), &mut locks) {
		return Err(Error::new("the action page changed".to_owned()));
	}
	let instance = get_instance_mut(&context, &mut locks).await?.ok_or_else(|| Error::new("action not found".to_owned()))?;
	let state = instance.states.get_mut(index as usize).ok_or_else(|| Error::new("action state not found".to_owned()))?;
	let original = state.clone();
	let changed = match target {
		ColourTarget::Icon => std::mem::replace(&mut state.icon_colour, colour) != state.icon_colour,
		ColourTarget::Background => {
			let new_colour = colour.unwrap_or_else(|| "transparent".to_owned());
			std::mem::replace(&mut state.background_colour, new_colour) != state.background_colour
		}
		ColourTarget::Text | ColourTarget::Stroke => {
			let new_colour = colour.ok_or_else(|| anyhow::anyhow!("text and outline require an RGB colour"))?;
			let field = match target {
				ColourTarget::Text => &mut state.colour,
				_ => &mut state.stroke_colour,
			};
			std::mem::replace(field, new_colour) != *field
		}
	};
	if !changed {
		return Ok(original);
	}
	let result = state.clone();
	let title_update = matches!(target, ColourTarget::Text | ColourTarget::Stroke).then(|| instance.clone());
	if let Err(error) = save_profile_now(&context.device, &mut locks).await {
		if let Ok(Some(instance)) = get_instance_mut(&context, &mut locks).await {
			instance.states[index as usize] = original;
		}
		return Err(error.into());
	}
	drop(locks);
	if let Some(instance) = title_update
		&& let Err(error) = crate::events::outbound::states::title_parameters_did_change(&instance, index).await
	{
		log::warn!("Failed to notify plugin of updated title colours: {error}");
	}
	Ok(result)
}

#[derive(serde::Deserialize)]
pub struct LibraryIconColour {
	colour: Option<String>,
}

#[command]
pub async fn set_library_icon(context: ActionContext, index: u16, image: String, icon_colour: Option<LibraryIconColour>, image_scale: Option<u8>) -> Result<(), Error> {
	if !image.starts_with("data:image/png;base64,") || image.len() > 600_000 {
		return Err(Error::new("invalid PNG icon".to_owned()));
	}
	if image_scale.is_some_and(|scale| !(10..=200).contains(&scale)) {
		return Err(Error::new("invalid icon scale".to_owned()));
	}
	let colour = icon_colour.map(|edit| colour_value(edit.colour, &ColourTarget::Icon)).transpose()?;
	let mut locks = acquire_locks_mut().await;
	if !is_active_context(&(&context).into(), &mut locks) {
		return Err(Error::new("the action page changed".to_owned()));
	}
	let instance = get_instance_mut(&context, &mut locks).await?.ok_or_else(|| Error::new("action not found".to_owned()))?;
	let state = instance.states.get_mut(index as usize).ok_or_else(|| Error::new("action state not found".to_owned()))?;
	if state.image_override.as_ref() == Some(&image) && colour.as_ref().is_none_or(|colour| &state.icon_colour == colour) && image_scale.is_none_or(|scale| state.image_scale == scale) {
		return Ok(());
	}
	let original = state.image_override.replace(image);
	let original_colour = state.icon_colour.clone();
	let original_scale = state.image_scale;
	if let Some(scale) = image_scale {
		state.image_scale = scale;
	}
	if let Some(colour) = colour {
		state.icon_colour = colour;
	}
	if let Err(error) = save_profile_now(&context.device, &mut locks).await {
		if let Ok(Some(instance)) = get_instance_mut(&context, &mut locks).await {
			let state = &mut instance.states[index as usize];
			state.image_override = original;
			state.icon_colour = original_colour;
			state.image_scale = original_scale;
		}
		return Err(error.into());
	}
	Ok(())
}

#[command]
pub async fn set_instance_settings(context: ActionContext, settings: serde_json::Value) -> Result<(), Error> {
	let mut locks = acquire_locks_mut().await;
	let Some(instance) = get_instance_mut(&context, &mut locks).await? else {
		return Ok(());
	};
	if instance.action.uuid == crate::shared::OPEN_FOLDER {
		folder_keys::link_orphan(&mut locks, context, settings)?;
		return Ok(());
	}
	let picker_settings = crate::profile_picker::is_picker(instance).then(|| {
		let background = instance.states.get(instance.current_state as usize).map(|state| state.background_colour.clone()).unwrap_or_default();
		(settings.clone(), background)
	});
	instance.settings = settings;
	save_profile_now(&context.device, &mut locks).await?;
	if let Some((settings, background)) = picker_settings {
		crate::profile_picker::reset(&context);
		let rendered_context = (&context).into();
		if is_active_context(&rendered_context, &mut locks) {
			let draw = async {
				let image = crate::profile_picker::render(&context, &settings, &background, &mut locks.device_stores)?;
				crate::events::outbound::devices::update_image(rendered_context, None, Some(image)).await
			};
			if let Err(error) = draw.await {
				log::warn!("Failed to redraw the profile picker: {error}");
			}
		}
	}
	Ok(())
}

#[command]
pub async fn set_close_app_on_hold(context: ActionContext, enabled: bool) -> Result<(), Error> {
	set_launcher_flag(context, enabled, |instance| &mut instance.close_app_on_hold).await
}

#[command]
pub async fn set_show_app_running(context: ActionContext, enabled: bool) -> Result<(), Error> {
	set_launcher_flag(context, enabled, |instance| &mut instance.show_app_running).await
}

async fn set_launcher_flag(context: ActionContext, enabled: bool, flag: fn(&mut ActionInstance) -> &mut bool) -> Result<(), Error> {
	let mut locks = acquire_locks_mut().await;
	let instance = get_instance_mut(&context, &mut locks)
		.await?
		.filter(|instance| crate::app_launcher::supports(instance))
		.ok_or_else(|| anyhow::anyhow!("This key does not support launcher options"))?;
	let previously_showed_indicator = instance.show_app_running;
	let previous = std::mem::replace(flag(instance), enabled);
	let indicator_changed = previously_showed_indicator != instance.show_app_running;
	let target = crate::app_presence::target(instance).map(str::to_owned);
	if let Err(error) = save_profile_now(&context.device, &mut locks).await {
		if let Ok(Some(instance)) = get_instance_mut(&context, &mut locks).await {
			*flag(instance) = previous;
		}
		return Err(error.into());
	}
	if is_active_context(&(&context).into(), &mut locks) {
		crate::app_presence::set_target(&context, target.as_deref());
		if indicator_changed && let Some(app) = crate::APP_HANDLE.get() {
			let _ = update_state(app, context, &mut locks).await;
		}
	}
	Ok(())
}

#[command]
pub async fn set_child_delay(parent_context: ActionContext, index: usize, delay_ms: u64) -> Result<serde_json::Value, Error> {
	let mut locks = acquire_locks_mut().await;
	let Some(parent) = get_instance_mut(&parent_context, &mut locks).await? else {
		return Ok(serde_json::Value::Null);
	};

	let delays = parent.settings.get_mut("delays").and_then(|v| v.as_array_mut());
	if let Some(arr) = delays {
		if arr.len() <= index {
			arr.resize(index + 1, serde_json::json!(100));
		}
		arr[index] = serde_json::json!(delay_ms);
	} else {
		if !parent.settings.is_object() {
			parent.settings = serde_json::Value::Object(serde_json::Map::new());
		}
		let map = parent.settings.as_object_mut().unwrap();
		let mut arr = vec![serde_json::json!(100); index + 1];
		arr[index] = serde_json::json!(delay_ms);
		map.insert("delays".to_string(), serde_json::Value::Array(arr));
	}
	let parent_settings = parent.settings.clone();

	save_profile_now(&parent_context.device, &mut locks).await?;
	Ok(parent_settings)
}

#[command]
pub async fn update_image(context: Context, image: Option<String>, encoder_icon: Option<crate::encoder_layouts::EncoderIcon>) {
	let mut locks = crate::store::profiles::acquire_locks_mut().await;
	let Ok((profile, address)) = active_page(&context.device, &locks.profile_stores, &mut locks.device_stores) else {
		return;
	};
	if context.profile != profile.id || context.address() != address {
		return;
	}
	let encoder = if context.controller == "Encoder" {
		use base64::Engine;
		if let Some((_, data)) = image.as_deref().and_then(|image| image.split_once(',')) {
			match async {
				let bytes = base64::engine::general_purpose::STANDARD.decode(data)?;
				crate::encoder_layouts::generate_encoder_image(&context, &bytes, encoder_icon.as_ref(), &mut locks).await
			}
			.await
			{
				Ok(layout) => Some(layout),
				Err(error) => {
					log::warn!("Failed to render device encoder image: {error}");
					return;
				}
			}
		} else {
			None
		}
	} else {
		None
	};
	if let Err(error) = crate::events::outbound::devices::update_image(context, image, encoder).await {
		log::warn!("Failed to update device image: {error}");
	}
}

#[command]
pub async fn trigger_virtual_press(context: Context) -> Result<(), Error> {
	{
		let mut locks = acquire_locks_mut().await;
		if !is_active_context(&context, &mut locks) {
			return Ok(());
		}
	}
	let event = || crate::events::inbound::PayloadEvent {
		payload: crate::events::inbound::devices::PressPayload {
			device: context.device.clone(),
			position: context.position,
		},
	};
	match context.controller.as_str() {
		"Keypad" => {
			crate::events::inbound::devices::key_down(event()).await?;
			tokio::time::sleep(std::time::Duration::from_millis(100)).await;
			crate::events::inbound::devices::key_up(event()).await?;
		}
		"Encoder" => {
			crate::events::inbound::devices::encoder_down(event()).await?;
			tokio::time::sleep(std::time::Duration::from_millis(100)).await;
			crate::events::inbound::devices::encoder_up(event()).await?;
		}
		_ => {}
	}

	Ok(())
}

#[derive(Clone, serde::Serialize)]
struct KeyMovedEvent {
	context: Context,
	pressed: bool,
}

pub async fn key_moved(app: &AppHandle, context: Context, pressed: bool) -> Result<(), anyhow::Error> {
	let window = app.get_webview_window("main").unwrap();
	window.emit("key_moved", KeyMovedEvent { context, pressed })?;
	Ok(())
}

#[cfg(test)]
mod colour_tests {
	use super::*;

	#[test]
	fn action_background_accepts_rgba_but_icon_accepts_only_rgb() {
		assert_eq!(colour_value(Some("#ff000080".into()), &ColourTarget::Background).unwrap().as_deref(), Some("#FF000080"));
		assert!(colour_value(Some("#ff000080".into()), &ColourTarget::Icon).is_err());
		assert!(colour_value(Some("#ff0000yy".into()), &ColourTarget::Background).is_err());
		assert_eq!(colour_value(Some("#fa5252".into()), &ColourTarget::Icon).unwrap().as_deref(), Some("#FA5252"));
		for target in [ColourTarget::Text, ColourTarget::Stroke] {
			assert!(colour_value(Some("#ff000080".into()), &target).is_err());
			assert_eq!(colour_value(Some("#fFfFfF".into()), &target).unwrap().as_deref(), Some("#FFFFFF"));
		}
	}
}
