use crate::shared::{ActionContext, ActionInstance, DEVICES};
use crate::store::profiles::{DeviceStores, get_device_profiles};

use anyhow::Result;
use dashmap::DashMap;
use image::DynamicImage;
use serde_json::Value;
use std::sync::{LazyLock, Mutex};
use streamdeck_strip_render::strip_renderer::StripRenderer;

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

	fn neighbors(&self, current: &str) -> (Option<&str>, Option<&str>) {
		if self.profiles.len() <= 1 {
			return (None, None);
		}
		(self.rotate(current, -1), self.rotate(current, 1))
	}
}

pub fn clear(device: &str) {
	PREVIEWS.retain(|context, _| context.device != device);
}

pub fn reset(context: &ActionContext) {
	PREVIEWS.remove(context);
}

pub fn rotate(context: &ActionContext, settings: &Value, background: &str, stores: &mut DeviceStores, ticks: i16) -> Result<DynamicImage> {
	let Some(choices) = Choices::read(context, settings, stores)? else {
		reset(context);
		return render_profiles(None, None, None, background);
	};
	let highlighted = choices.highlighted(context);
	let Some(profile) = choices.rotate(highlighted, ticks) else {
		return render_profiles(None, None, None, background);
	};
	let (previous, next) = choices.neighbors(profile);
	let image = render_profiles(previous, Some(profile), next, background)?;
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

pub fn render(context: &ActionContext, settings: &Value, background: &str, stores: &mut DeviceStores) -> Result<DynamicImage> {
	let Some(choices) = Choices::read(context, settings, stores)? else {
		return render_profiles(None, None, None, background);
	};
	let highlighted = choices.highlighted(context);
	let (previous, next) = choices.neighbors(highlighted);
	render_profiles(previous, Some(highlighted), next, background)
}

fn profile_label(profile: &str) -> std::borrow::Cow<'_, str> {
	match profile.rsplit_once('/') {
		Some((group, name)) => format!("{name} · {group}").into(),
		None => profile.into(),
	}
}

fn render_profiles(previous: Option<&str>, current: Option<&str>, next: Option<&str>, background: &str) -> Result<DynamicImage> {
	let mut renderer = RENDERER.lock().map_err(|_| anyhow::anyhow!("profile picker renderer lock poisoned"))?;
	if renderer.is_none() {
		*renderer = Some(crate::encoder_layouts::new_renderer(serde_json::from_str::<Value>(include_str!(
			"../../static/encoder_layouts/profile-picker.json"
		))?)?);
	}
	let renderer = renderer.as_mut().unwrap();
	crate::encoder_layouts::set_background(renderer, background)?;
	renderer.set_feedback(serde_json::json!({
		"previous": profile_label(previous.unwrap_or("")),
		"profile": profile_label(current.unwrap_or("—")),
		"next": profile_label(next.unwrap_or("")),
	}))?;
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
	fn neighbors_follow_the_dial_order_and_hide_when_only_one_profile_exists() {
		let mut list = choices();
		assert_eq!(list.neighbors("Default"), (Some("Work/Studio"), Some("Music")));
		assert_eq!(list.neighbors("Work/OBS"), (Some("Music"), Some("Work/Studio")));
		list.profiles.truncate(2);
		assert_eq!(list.neighbors("Default"), (Some("Music"), Some("Music")));
		list.profiles.truncate(1);
		assert_eq!(list.neighbors("Default"), (None, None));
	}

	#[test]
	fn strip_renders_three_rows_with_an_accent_and_clears_unused_rows() {
		let grouped = render_profiles(Some("Music"), Some("Work/OBS"), Some("Studio"), "transparent").unwrap().to_rgba8();
		let plain = render_profiles(Some("Music"), Some("OBS"), Some("Studio"), "transparent").unwrap().to_rgba8();
		let single = render_profiles(None, Some("OBS"), None, "transparent").unwrap().to_rgba8();
		assert_eq!(grouped.dimensions(), (200, 100));
		assert_ne!(grouped, plain);
		let has_text = |image: &image::RgbaImage, start, end| image.enumerate_pixels().any(|(_, y, p)| y >= start && y < end && p.0[..3].iter().any(|&channel| channel > 80));
		assert!(has_text(&grouped, 6, 28));
		assert!(has_text(&grouped, 72, 94));
		assert!(
			grouped
				.enumerate_pixels()
				.any(|(_, y, image::Rgba([r, _, b, _]))| { (32..68).contains(&y) && *b > 180 && u16::from(*b) > u16::from(*r) + 40 })
		);
		assert!(!has_text(&single, 6, 28));
		assert!(!has_text(&single, 72, 94));
	}
}
