use crate::shared::{ActionContext, ActionInstance, DEVICES};
use crate::store::profiles::{DeviceStores, get_device_profiles};

use anyhow::Result;
use dashmap::DashMap;
use image::DynamicImage;
use serde_json::Value;
use std::sync::{LazyLock, Mutex};
use streamdeck_strip_render::{get_incremental_renderer, strip_renderer::StripRenderer};

pub const STARTERPACK: &str = "com.amansprojects.starterpack.sdPlugin";
pub const SWITCH_PROFILE: &str = "com.amansprojects.starterpack.switchprofile";

#[derive(PartialEq, Eq)]
struct Preview {
	device: String,
	active: String,
	profile: String,
}

static PREVIEWS: LazyLock<DashMap<ActionContext, Preview>> = LazyLock::new(DashMap::new);
static RENDERER: Mutex<Option<StripRenderer>> = Mutex::new(None);

pub fn is_switch_profile(instance: &ActionInstance) -> bool {
	instance.action.plugin == STARTERPACK && instance.action.uuid == SWITCH_PROFILE
}

pub fn is_picker(instance: &ActionInstance) -> bool {
	instance.context.controller == "Encoder" && is_switch_profile(instance)
}

struct Choices {
	device: String,
	active: String,
	profiles: Vec<String>,
}

impl Choices {
	fn read(context: &ActionContext, settings: &Value, stores: &mut DeviceStores) -> Result<Option<Self>> {
		let device = settings.get("device").and_then(Value::as_str).filter(|id| !id.is_empty()).unwrap_or(&context.device);
		if !DEVICES.contains_key(device) {
			return Ok(None);
		}
		let mut profiles = get_device_profiles(device)?;
		profiles.sort_unstable();
		profiles.dedup();
		let active = if device == context.device {
			context.profile.clone()
		} else {
			stores.get_selected_profile(device)?
		};
		Ok(Some(Self {
			device: device.to_owned(),
			active,
			profiles,
		}))
	}

	fn matching_profile(&self, preview: &Preview) -> Option<&str> {
		if preview.device != self.device || preview.active != self.active {
			return None;
		}
		self.profiles.iter().find(|profile| **profile == preview.profile).map(String::as_str)
	}

	fn highlighted(&self, context: &ActionContext) -> &str {
		PREVIEWS.get(context).and_then(|preview| self.matching_profile(&preview)).unwrap_or(&self.active)
	}

	fn confirm(&self, preview: &Preview) -> Option<&str> {
		self.matching_profile(preview).filter(|profile| *profile != self.active)
	}

	fn rotate(&self, current: &str, ticks: i16) -> Option<&str> {
		let count = self.profiles.len() as i64;
		if count == 0 {
			return None;
		}
		let index = self.profiles.iter().position(|profile| profile == current).unwrap_or(0) as i64;
		Some(&self.profiles[(index + i64::from(ticks)).rem_euclid(count) as usize])
	}
}

pub fn clear(device: &str) {
	PREVIEWS.retain(|context, _| context.device != device);
}

pub fn reset(context: &ActionContext) {
	PREVIEWS.remove(context);
}

pub fn rotate(context: &ActionContext, settings: &Value, stores: &mut DeviceStores, ticks: i16) -> Result<DynamicImage> {
	let Some(choices) = Choices::read(context, settings, stores)? else {
		reset(context);
		return render_name(None);
	};
	let highlighted = choices.highlighted(context);
	let Some(profile) = choices.rotate(highlighted, ticks) else {
		return render_name(None);
	};
	let image = render_name(Some(profile))?;
	PREVIEWS.insert(
		context.clone(),
		Preview {
			device: choices.device.clone(),
			active: choices.active.clone(),
			profile: profile.to_owned(),
		},
	);
	Ok(image)
}

pub fn confirm(context: &ActionContext, settings: &Value, stores: &mut DeviceStores) -> Result<Option<(String, String)>> {
	let choices = Choices::read(context, settings, stores)?;
	let preview = PREVIEWS.remove(context).map(|(_, preview)| preview);
	Ok(choices.and_then(|choices| {
		let profile = choices.confirm(&preview?).map(str::to_owned)?;
		Some((choices.device, profile))
	}))
}

pub fn render(context: &ActionContext, settings: &Value, stores: &mut DeviceStores) -> Result<DynamicImage> {
	let choices = Choices::read(context, settings, stores)?;
	render_name(choices.as_ref().map(|choices| choices.highlighted(context)))
}

fn render_name(profile: Option<&str>) -> Result<DynamicImage> {
	let label = profile.unwrap_or("—");
	let (group, name) = label.rsplit_once('/').unwrap_or(("", label));
	let mut renderer = RENDERER.lock().map_err(|_| anyhow::anyhow!("profile picker renderer lock poisoned"))?;
	if renderer.is_none() {
		*renderer = Some(get_incremental_renderer(
			serde_json::from_str::<Value>(include_str!("../../static/encoder_layouts/profile-picker.json"))?,
			None,
		)?);
	}
	let renderer = renderer.as_mut().unwrap();
	renderer.set_feedback(serde_json::json!({ "group": group, "profile": name }))?;
	Ok(DynamicImage::ImageRgba8(renderer.get_image()))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn choices() -> Choices {
		Choices {
			device: "sd-target".to_owned(),
			active: "Default".to_owned(),
			profiles: ["Default", "Music", "Work/OBS", "Work/Studio"].map(str::to_owned).to_vec(),
		}
	}

	#[test]
	fn rotation_wraps_in_both_directions_and_counts_ticks() {
		let mut choices = choices();
		assert_eq!(choices.rotate("Default", -1), Some("Work/Studio"));
		assert_eq!(choices.rotate("Work/Studio", 1), Some("Default"));
		assert_eq!(choices.rotate("Default", 2), Some("Work/OBS"));
		assert_eq!(choices.rotate("Music", 0), Some("Music"));
		assert_eq!(choices.active, "Default");
		choices.profiles.truncate(1);
		assert_eq!(choices.rotate("Default", i16::MIN), Some("Default"));
	}

	#[test]
	fn confirmation_requires_the_same_device_active_profile_and_available_highlight() {
		let mut choices = choices();
		let mut preview = Preview {
			device: choices.device.clone(),
			active: choices.active.clone(),
			profile: "Work/OBS".to_owned(),
		};
		assert_eq!(choices.confirm(&preview), Some("Work/OBS"));
		preview.device = "sd-different".to_owned();
		assert_eq!(choices.confirm(&preview), None);
		preview.device = choices.device.clone();
		choices.active = "Music".to_owned();
		assert_eq!(choices.confirm(&preview), None);
		preview.active = choices.active.clone();
		choices.profiles.remove(2);
		assert_eq!(choices.confirm(&preview), None);
	}

	#[test]
	fn touch_strip_renderer_updates_name_and_group() {
		let grouped = render_name(Some("Work/OBS")).unwrap().to_rgba8();
		let plain = render_name(Some("OBS")).unwrap().to_rgba8();
		let other = render_name(Some("Music")).unwrap().to_rgba8();
		assert_eq!(plain.dimensions(), (200, 100));
		assert_ne!(plain, grouped);
		assert_ne!(plain, other);
	}
}
