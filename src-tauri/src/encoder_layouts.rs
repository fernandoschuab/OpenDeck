use crate::shared::{ActionInstance, ActionState, Encoder, config_dir};
use crate::store::profiles::{LocksMut, get_slot_mut};

use std::path::{Path, PathBuf};

use anyhow::Context;
use image::imageops::overlay;
use image::{DynamicImage, Rgba, RgbaImage};
use log::{trace, warn};
use serde_json::{Map, Value};
use streamdeck_strip_render::{
	get_incremental_renderer,
	layout::{LayoutItem, PixmapSource},
	strip_renderer::StripRenderer,
};

const BACKGROUND_LAYER: &str = "$opendeck-user-background";

pub fn new_renderer(mut layout: Value) -> Result<StripRenderer, anyhow::Error> {
	let items = layout.get_mut("items").and_then(Value::as_array_mut).context("encoder layout has no items")?;
	// Keep relative stacking and leave the lowest layer available for the user's background.
	let mut layers: Vec<_> = items.iter().map(|item| item.get("zOrder").and_then(Value::as_u64).unwrap_or(0)).collect();
	layers.sort_unstable();
	layers.dedup();
	for item in items.iter_mut() {
		let order = item.get("zOrder").and_then(Value::as_u64).unwrap_or(0);
		let rank = layers.binary_search(&order).unwrap() + 1;
		if let Some(fields) = item.as_object_mut() {
			fields.insert("zOrder".to_owned(), Value::from(rank));
		}
	}
	items.push(serde_json::json!({
		"key": BACKGROUND_LAYER,
		"type": "text",
		"rect": [0, 0, 200, 100],
	}));
	get_incremental_renderer(layout, None)
}

pub fn set_background(renderer: &mut StripRenderer, colour: &str) -> Result<(), anyhow::Error> {
	let opaque;
	let colour = if colour.starts_with('#') && colour.len() == 9 && colour[1..].bytes().all(|byte| byte.is_ascii_hexdigit()) {
		let Rgba([red, green, blue, _]) = background_pixel(colour);
		opaque = format!("#{red:02X}{green:02X}{blue:02X}");
		&opaque
	} else {
		colour
	};
	renderer.set_feedback(serde_json::json!({ (BACKGROUND_LAYER): { "background": colour } }))?;
	Ok(())
}

#[derive(serde::Deserialize)]
pub struct EncoderIcon {
	colour: Option<String>,
	scale: u8,
	image: String,
}

impl EncoderIcon {
	fn for_state(&self, state: &ActionState) -> Option<String> {
		let scale = if state.image_scale == 0 { 100 } else { state.image_scale.max(10) };
		(self.colour == state.icon_colour
			&& self.scale == scale
			&& (self.colour.is_some() || state.image_override.is_some())
			&& self.image.starts_with("data:image/png;base64,")
			&& self.image.len() <= 600_000)
			.then(|| self.image.clone())
	}
}

fn background_pixel(colour: &str) -> Rgba<u8> {
	let parsed = colour.strip_prefix('#').and_then(|hex| {
		let value = u32::from_str_radix(hex, 16).ok()?;
		match hex.len() {
			6 => Some((value, 255)),
			8 => Some((value >> 8, value & 0xff)),
			_ => None,
		}
	});
	let (rgb, alpha) = parsed.unwrap_or((0, 255));
	// The encoder's physical background is black.
	let channel = |shift: u32| ((((rgb >> shift) & 0xff) * alpha + 127) / 255) as u8;
	Rgba([channel(16), channel(8), channel(0), 255])
}

pub async fn generate_encoder_image(context: &crate::shared::Context, fallback: &[u8], icon: Option<&EncoderIcon>, locks: &mut LocksMut<'_>) -> Result<DynamicImage, anyhow::Error> {
	let slot = get_slot_mut(context, locks).await?;
	if let Some(instance) = slot.as_ref().filter(|instance| crate::profile_picker::is_picker(instance)) {
		let context = instance.context.clone();
		let settings = instance.settings.clone();
		let background = instance.states.get(instance.current_state as usize).map(|state| state.background_colour.clone()).unwrap_or_default();
		return crate::profile_picker::render(&context, &settings, &background, &mut locks.device_stores);
	}

	let background = slot
		.as_ref()
		.and_then(|instance| instance.states.get(instance.current_state as usize))
		.map(|state| background_pixel(&state.background_colour))
		.unwrap_or(Rgba([0, 0, 0, 255]));

	// We need to borrow the encoder instance to render the image, so we'll take it, then give it back when we're done.
	let img = if let Some(instance) = slot {
		if let Some(mut encoder) = instance.action.encoder.take() {
			let result = get_encoder_image(&mut encoder, instance, icon).context("Failed to render encoder image");
			instance.action.encoder = Some(encoder);
			Some(result?)
		} else {
			None
		}
	} else {
		None
	};

	match img {
		Some(img) => Ok(img),
		None => {
			// If we get here, this is either an Encoder action that doesn't have an Encoder config in the manifest, or we were
			// unable to locate the instance for this action. This realistically shouldn't happen, but if it does, we'll fall back
			// to rendering what was provided to this function call.
			trace!("No encoder instance / config found for action; using fallback image");

			let mut fallback_canvas = RgbaImage::from_pixel(200, 100, background);
			let fallback_img = image::load_from_memory(fallback)
				.context("Failed to decode fallback image")?
				.resize(72, 72, image::imageops::FilterType::Nearest);

			overlay(&mut fallback_canvas, &fallback_img.to_rgba8(), 64, 14);

			Ok(DynamicImage::ImageRgba8(fallback_canvas))
		}
	}
}

fn get_encoder_image(encoder: &mut Encoder, instance: &ActionInstance, icon: Option<&EncoderIcon>) -> Result<DynamicImage, anyhow::Error> {
	let Some(ref mut renderer) = encoder.layout_parsed else {
		// Something's gone horribly wrong here; we should have a layout. Render a blank image.
		return Ok(DynamicImage::new_rgb8(200, 100));
	};

	let path = config_dir().join("plugins").join(&instance.action.plugin);
	let path_canonical = path.canonicalize()?;

	let state_idx = instance.current_state as usize;

	// Override the title if it's set in the state.
	let override_title = {
		let t = instance.states[state_idx]
			.text_override
			.clone()
			.filter(|s| !s.is_empty())
			.unwrap_or_else(|| instance.states[state_idx].text.clone());
		(!t.is_empty()).then_some(t)
	};

	// Similar to the title, except for the rendered icon.
	let state_image = &instance.states[state_idx].image.trim();
	let state = &instance.states[state_idx];
	let override_icon = icon.and_then(|icon| icon.for_state(state)).or_else(|| state.image_override.clone());

	// We need to do small item corrections here.
	let mut feedback = Map::new();
	let layout = renderer.layout();

	// If the layout doesn't have a title, fall back to the action title.
	if let Some(title) = layout.item("title")
		&& let LayoutItem::Text(title) = title
		&& title.value.as_deref().is_none_or(str::is_empty)
	{
		feedback.insert("title".to_string(), Value::String(instance.action.name.clone()));
	}

	// If the layout doesn't have an icon, fall back to the state image.
	if let Some(icon) = layout.item("icon")
		&& let LayoutItem::Pixmap(icon) = icon
		&& icon.value == PixmapSource::None
	{
		feedback.insert("icon".to_string(), Value::String(state_image.to_string()));
	}

	// Expand and sandbox every pixmap item's relative file path.
	for item in &layout.items {
		let LayoutItem::Pixmap(p) = item else { continue };
		let PixmapSource::File(v) = &p.value else { continue };
		if v.is_empty() {
			continue;
		}

		let resolved = {
			// We need to make sure this path isn't already canonical.
			let candidate = if Path::new(v).is_absolute() { PathBuf::from(v) } else { path.join(v) };
			match candidate.canonicalize() {
				Ok(resolved) if resolved.starts_with(&path_canonical) => resolved.to_string_lossy().into_owned(),
				Ok(resolved) => {
					warn!("Attempted to load image outside of base path: {resolved:?}");
					String::new()
				}
				Err(_) => {
					warn!("Unable to canonicalize path: {candidate:?}");
					String::new()
				}
			}
		};

		feedback.insert(item.key().to_string(), Value::String(resolved));
	}

	// Send changes to the renderer; note that the overrides are NOOP if they haven't changed.
	set_background(renderer, &state.background_colour)?;
	renderer.set_icon_override(override_icon);
	renderer.set_title_override(override_title);
	renderer.set_feedback(Value::Object(feedback))?;
	Ok(DynamicImage::ImageRgba8(renderer.get_image()))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn encoder_artwork_requires_the_committed_icon_scale() {
		let icon = EncoderIcon {
			colour: None,
			scale: 120,
			image: "data:image/png;base64,AAAA".into(),
		};
		let mut state = ActionState {
			image_override: Some("user.png".into()),
			..Default::default()
		};
		assert_eq!(icon.for_state(&state), None);
		state.image_scale = 120;
		assert_eq!(icon.for_state(&state).as_deref(), Some(icon.image.as_str()));
		state.icon_colour = Some("#FFFFFF".into());
		assert_eq!(icon.for_state(&state), None);
	}

	#[test]
	fn user_background_preserves_black_foreground_and_can_be_removed() {
		let mut renderer = new_renderer(serde_json::json!({
			"id": "user-background-test",
			"items": [{
				"key": "foreground",
				"type": "text",
				"rect": [20, 30, 60, 40],
				"background": "#000000"
			}]
		}))
		.unwrap();
		set_background(&mut renderer, "#CA4819").unwrap();
		let image = renderer.get_image();
		assert_eq!(*image.get_pixel(0, 0), Rgba([202, 72, 25, 255]));
		assert_eq!(*image.get_pixel(40, 40), Rgba([0, 0, 0, 255]));

		set_background(&mut renderer, "#FF000080").unwrap();
		assert_eq!(*renderer.get_image().get_pixel(0, 0), background_pixel("#FF000080"));
		assert_eq!(background_pixel("#FF000080"), Rgba([128, 0, 0, 255]));

		set_background(&mut renderer, "transparent").unwrap();
		assert_eq!(*renderer.get_image().get_pixel(0, 0), Rgba([0, 0, 0, 255]));
	}
}
