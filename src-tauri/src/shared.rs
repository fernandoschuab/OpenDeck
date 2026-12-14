use std::collections::HashMap;
use std::env::var;
use std::path::Path;
use std::sync::LazyLock;

use serde::{Deserialize, Deserializer, Serialize, de::Visitor};
use serde_inline_default::serde_inline_default;

use anyhow::{Result, bail};
use dashmap::DashMap;
use streamdeck_strip_render::strip_renderer::StripRenderer;
use tauri::Manager;
use tokio::sync::RwLock;

pub const PRODUCT_NAME: &str = include_str!("../../product_name.txt").trim_ascii();

pub fn copy_dir(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> Result<(), std::io::Error> {
	use std::fs;
	fs::create_dir_all(&dst)?;
	for entry in fs::read_dir(src)?.flatten() {
		if entry.file_type()?.is_dir() {
			copy_dir(entry.path(), dst.as_ref().join(entry.file_name()))?;
		} else {
			fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
		}
	}
	Ok(())
}

/// Metadata of a device.
#[serde_inline_default]
#[derive(Clone, Deserialize, Serialize)]
pub struct DeviceInfo {
	pub id: String,
	#[serde_inline_default(String::new())]
	pub plugin: String,
	pub name: String,
	pub rows: u8,
	pub columns: u8,
	pub encoders: u8,
	#[serde_inline_default(0)]
	pub touchpoints: u8,
	#[serde_inline_default(0)]
	pub infobars: u8,
	pub r#type: u8,
}

pub static DEVICES: LazyLock<DashMap<String, DeviceInfo>> = LazyLock::new(DashMap::new);

/// Get the application configuration directory.
pub fn config_dir() -> std::path::PathBuf {
	let app_handle = crate::APP_HANDLE.get().unwrap();
	app_handle.path().app_config_dir().unwrap()
}

/// Get the application log directory.
pub fn log_dir() -> std::path::PathBuf {
	let app_handle = crate::APP_HANDLE.get().unwrap();
	app_handle.path().app_log_dir().unwrap()
}

/// Get whether or not the application is running inside the Flatpak sandbox.
pub fn is_flatpak() -> bool {
	var("FLATPAK_ID").is_ok() || var("container").map(|x| x.to_lowercase().trim() == "flatpak").unwrap_or(false)
}

/// Restart the application.
pub fn restart(app: &tauri::AppHandle) -> ! {
	#[cfg(windows)]
	futures::executor::block_on(tokio::task::unconstrained(crate::plugins::deactivate_plugins()));

	app.restart()
}

/// Convert an icon specified in a plugin manifest to its full path.
pub fn convert_icon(path: String) -> String {
	if Path::new(&(path.clone() + ".svg")).exists() {
		path + ".svg"
	} else if Path::new(&(path.clone() + "@2x.png")).exists() {
		path + "@2x.png"
	} else if Path::new(&(path.clone() + ".png")).exists() {
		path + ".png"
	} else {
		path
	}
}

#[derive(Clone, Copy, Serialize)]
pub struct FontSize(pub u16);
impl<'de> Deserialize<'de> for FontSize {
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where
		D: Deserializer<'de>,
	{
		struct MyVisitor;

		impl Visitor<'_> for MyVisitor {
			type Value = FontSize;

			fn expecting(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
				fmt.write_str("integer or string")
			}

			fn visit_u64<E>(self, val: u64) -> Result<Self::Value, E>
			where
				E: serde::de::Error,
			{
				Ok(FontSize(val as u16))
			}

			fn visit_str<E>(self, val: &str) -> Result<Self::Value, E>
			where
				E: serde::de::Error,
			{
				match val.parse::<u64>() {
					Ok(val) => self.visit_u64(val),
					Err(_) => Err(E::custom("failed to parse integer")),
				}
			}
		}

		deserializer.deserialize_any(MyVisitor)
	}
}

/// A state of an action.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ActionState {
	#[serde(alias = "Image")]
	pub image: String,
	// Note: this is not a real manifest property; it is only used internally.
	#[serde(alias = "ImageOverride")]
	pub image_override: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub icon_colour: Option<String>,
	// Note: this is not a real manifest property; it is only used internally.
	#[serde(alias = "ImageScale")]
	pub image_scale: u8,
	// Note: this is not a real manifest property; it is only used internally.
	#[serde(alias = "BackgroundColour")]
	pub background_colour: String,
	#[serde(alias = "Name")]
	pub name: String,
	#[serde(alias = "Title")]
	pub text: String,
	// Note: this is not a real manifest property; it is only used internally.
	#[serde(alias = "TitleOverride")]
	pub text_override: Option<String>,
	#[serde(alias = "ShowTitle")]
	pub show: bool,
	#[serde(alias = "TitleColor")]
	pub colour: String,
	// Note: this is not a real manifest property; it is only used internally.
	#[serde(alias = "TitleStroke")]
	pub stroke_colour: String,
	#[serde(alias = "TitleAlignment")]
	pub alignment: String,
	#[serde(alias = "FontFamily")]
	pub family: String,
	#[serde(alias = "FontStyle")]
	pub style: String,
	#[serde(alias = "FontSize")]
	pub size: FontSize,
	// Note: this is not a real manifest property; it is only used internally.
	#[serde(alias = "StrokeSize")]
	pub stroke_size: FontSize,
	#[serde(alias = "FontUnderline")]
	pub underline: bool,
}

impl Default for ActionState {
	fn default() -> Self {
		Self {
			image: "actionDefaultImage".to_owned(),
			image_override: None,
			icon_colour: None,
			image_scale: 100,
			background_colour: "#000000".to_owned(),
			name: String::new(),
			text: String::new(),
			text_override: None,
			show: true,
			colour: "#FFFFFF".to_owned(),
			stroke_colour: "#000000".to_owned(),
			alignment: "middle".to_owned(),
			family: "Liberation Sans".to_owned(),
			style: "Regular".to_owned(),
			size: FontSize(16),
			stroke_size: FontSize(3),
			underline: false,
		}
	}
}

#[serde_inline_default]
#[derive(Clone, Serialize, Deserialize)]
pub struct Category {
	pub icon: Option<String>,
	pub actions: Vec<Action>,
}

/// An action, deserialised from the plugin manifest.
#[serde_inline_default]
#[derive(Clone, Serialize, Deserialize)]
pub struct Action {
	#[serde(alias = "Name")]
	pub name: String,

	#[serde(alias = "UUID")]
	pub uuid: String,

	#[serde_inline_default(String::new())]
	pub plugin: String,

	#[serde_inline_default(String::new())]
	#[serde(alias = "Tooltip")]
	pub tooltip: String,

	#[serde_inline_default(String::new())]
	#[serde(alias = "Icon")]
	pub icon: String,

	#[serde_inline_default(false)]
	#[serde(alias = "DisableAutomaticStates")]
	pub disable_automatic_states: bool,

	#[serde_inline_default(true)]
	#[serde(alias = "VisibleInActionsList")]
	pub visible_in_action_list: bool,

	#[serde_inline_default(true)]
	#[serde(alias = "SupportedInMultiActions")]
	pub supported_in_multi_actions: bool,

	#[serde_inline_default(String::new())]
	#[serde(alias = "PropertyInspectorPath")]
	pub property_inspector: String,

	#[serde_inline_default(vec!["Keypad".to_owned()])]
	#[serde(alias = "Controllers")]
	pub controllers: Vec<String>,

	#[serde(default, alias = "Encoder")]
	pub encoder: Option<Encoder>,

	#[serde(alias = "States")]
	pub states: Vec<ActionState>,
}

/// An encoder, deserialised from the plugin manifest.
#[serde_inline_default]
#[derive(Clone, Serialize, Deserialize)]
pub struct Encoder {
	#[serde_inline_default(String::new())]
	#[serde(alias = "Icon")]
	pub icon: String,

	#[serde_inline_default(String::new())]
	#[serde(alias = "StackColor")]
	pub stack_color: String,

	#[serde(default, alias = "TriggerDescription")]
	pub trigger_description: TriggerDescription,

	#[serde_inline_default(String::new())]
	pub background: String,

	#[serde_inline_default(String::from("$X1"))]
	pub layout: String,

	// Note: this is not a real manifest property; it is only used internally.
	#[serde(skip)]
	pub layout_parsed: Option<StripRenderer>,
}

pub fn initialise_encoder_layout(action: &mut Action, layout: Option<String>) -> Result<(), anyhow::Error> {
	let Some(encoder) = action.encoder.as_mut() else { return Ok(()) };

	let load_layout = match layout.unwrap_or_else(|| encoder.layout.clone()) {
		s if s.is_empty() => "$X1".to_string(),
		s => s,
	};

	let layout = if load_layout.starts_with('$') {
		load_layout.clone()
	} else {
		let plugin_dir = config_dir().join("plugins").join(&action.plugin);
		let layout_file = plugin_dir.join(&load_layout);

		let Ok(plugin_dir) = plugin_dir.canonicalize() else {
			bail!("Failed to canonicalize plugin directory: {}", plugin_dir.display());
		};

		match layout_file.canonicalize() {
			Ok(resolved) if resolved.starts_with(&plugin_dir) => resolved.to_string_lossy().into_owned(),
			Ok(_) => {
				encoder.layout_parsed = None;
				bail!("Encoder layout path escapes plugin directory: {}", load_layout);
			}
			Err(error) => {
				encoder.layout_parsed = None;
				bail!("Failed to canonicalize encoder layout path {}: {}", load_layout, error);
			}
		}
	};

	match load_encoder_layout(&layout) {
		Ok(parsed) => encoder.layout_parsed = Some(crate::encoder_layouts::new_renderer(parsed)?),
		Err(error) => {
			encoder.layout_parsed = None;
			bail!("Failed to load encoder layout {}: {}", load_layout, error)
		}
	}
	Ok(())
}

fn load_encoder_layout(layout: &str) -> Result<serde_json::Value> {
	match layout {
		"$A0" => Ok(serde_json::from_str(include_str!("../../static/encoder_layouts/A0.json"))?),
		"$A1" => Ok(serde_json::from_str(include_str!("../../static/encoder_layouts/A1.json"))?),
		"$B1" => Ok(serde_json::from_str(include_str!("../../static/encoder_layouts/B1.json"))?),
		"$B2" => Ok(serde_json::from_str(include_str!("../../static/encoder_layouts/B2.json"))?),
		"$C1" => Ok(serde_json::from_str(include_str!("../../static/encoder_layouts/C1.json"))?),
		"$X1" => Ok(serde_json::from_str(include_str!("../../static/encoder_layouts/X1.json"))?),

		path_str => {
			if path_str.is_empty() {
				bail!("Encoder layout path is blank, ignoring");
			}

			// This doesn't match an existing built-in layout
			if path_str.starts_with('$') {
				bail!("Invalid encoder layout type: {}", path_str);
			}

			let path = Path::new(path_str);
			if !path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("json")) {
				bail!("Invalid encoder layout type: {}", path_str);
			}

			let content = std::fs::read_to_string(path)?;
			Ok(serde_json::from_str(&content)?)
		}
	}
}

/// Descriptions of touchstrip interaction response behaviours, to be shown to the user in the PI
#[serde_inline_default]
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct TriggerDescription {
	#[serde_inline_default(String::new())]
	#[serde(alias = "LongTouch")]
	pub long_touch: String,

	#[serde_inline_default(String::new())]
	#[serde(alias = "Push")]
	pub push: String,

	#[serde_inline_default(String::new())]
	#[serde(alias = "Rotate")]
	pub rotate: String,

	#[serde_inline_default(String::new())]
	#[serde(alias = "Touch")]
	pub touch: String,
}

pub const MAX_PAGES: usize = 10;

pub const OPEN_FOLDER: &str = "opendeck.openfolder";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PageAddress {
	pub folder: Option<u32>,
	pub page: u32,
}

impl std::fmt::Display for PageAddress {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self.folder {
			Some(folder) => write!(f, "f{folder}-{}", self.page),
			None => write!(f, "{}", self.page),
		}
	}
}

impl std::str::FromStr for PageAddress {
	type Err = anyhow::Error;

	fn from_str(raw: &str) -> Result<Self, Self::Err> {
		if let Some((folder, page)) = raw.strip_prefix('f').and_then(|value| value.split_once('-')) {
			return Ok(Self {
				folder: Some(folder.parse()?),
				page: page.parse()?,
			});
		}
		let page: u32 = raw.parse()?;
		if page as usize >= MAX_PAGES {
			bail!("page index out of bounds: {page}");
		}
		Ok(Self { folder: None, page })
	}
}

/// Location metadata of a slot.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Context {
	pub device: String,
	pub profile: String,
	#[serde(default)]
	pub page: u32,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub folder: Option<u32>,
	pub controller: String,
	pub position: u8,
}

/// Information about the slot and index an instance is located in.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde_with::SerializeDisplay, serde_with::DeserializeFromStr)]
pub struct ActionContext {
	pub device: String,
	pub profile: String,
	pub page: u32,
	pub folder: Option<u32>,
	pub controller: String,
	pub position: u8,
	pub index: u16,
}

impl std::fmt::Display for ActionContext {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}.{}.{}.{}.{}.{}", self.device, self.profile, self.address(), self.controller, self.position, self.index)
	}
}

impl std::str::FromStr for ActionContext {
	type Err = anyhow::Error;
	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let segments: Vec<&str> = s.split('.').collect();
		let len = segments.len();
		if len < 5 {
			return Err(anyhow::anyhow!("not enough segments"));
		}
		let index = u16::from_str(segments[len - 1])?;
		let position = u8::from_str(segments[len - 2])?;
		let controller = segments[len - 3].to_owned();
		let (device, profile, address) = if len >= 6 {
			let address: PageAddress = segments[len - 4].parse()?;
			let device = segments[0].to_owned();
			let profile = segments[1..len - 4].join(".");
			(device, profile, address)
		} else {
			(segments[0].to_owned(), segments[1].to_owned(), PageAddress::default())
		};
		Ok(Self {
			device,
			profile,
			page: address.page,
			folder: address.folder,
			controller,
			position,
			index,
		})
	}
}

impl Context {
	pub fn address(&self) -> PageAddress {
		PageAddress { folder: self.folder, page: self.page }
	}

	pub fn is_folder_back(&self) -> bool {
		self.folder.is_some() && self.controller == "Keypad" && self.position == 0
	}
}

impl ActionContext {
	pub fn address(&self) -> PageAddress {
		PageAddress { folder: self.folder, page: self.page }
	}

	pub fn from_context(context: Context, index: u16) -> Self {
		Self {
			device: context.device,
			profile: context.profile,
			page: context.page,
			folder: context.folder,
			controller: context.controller,
			position: context.position,
			index,
		}
	}
}

impl From<ActionContext> for Context {
	fn from(value: ActionContext) -> Self {
		Self {
			device: value.device,
			profile: value.profile,
			page: value.page,
			folder: value.folder,
			controller: value.controller,
			position: value.position,
		}
	}
}

impl From<&ActionContext> for Context {
	fn from(value: &ActionContext) -> Self {
		Self::from(value.clone())
	}
}

/// An instance of an action.
#[derive(Clone, Serialize, Deserialize)]
pub struct ActionInstance {
	pub action: Action,
	pub context: ActionContext,
	pub states: Vec<ActionState>,
	pub current_state: u16,
	pub settings: serde_json::Value,
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	pub close_app_on_hold: bool,
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	pub show_app_running: bool,
	pub children: Option<Vec<ActionInstance>>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Page {
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub id: Option<u32>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub name: Option<String>,
	pub keys: Vec<Option<ActionInstance>>,
	pub sliders: Vec<Option<ActionInstance>>,
	#[serde(default)]
	pub infobars: Vec<Option<ActionInstance>>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Folder {
	pub name: String,
	pub pages: Vec<Page>,
	pub next_page_id: u32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Profile {
	pub id: String,
	pub pages: Vec<Page>,
	#[serde(default)]
	pub folders: std::collections::BTreeMap<u32, Folder>,
	#[serde(default)]
	pub next_folder_id: u32,

	#[serde(skip)]
	pub stale: bool,
}

impl Profile {
	pub fn pages_in(&self, folder: Option<u32>) -> Option<&[Page]> {
		match folder {
			Some(id) => self.folders.get(&id).map(|folder| folder.pages.as_slice()),
			None => Some(&self.pages),
		}
	}

	pub fn pages_in_mut(&mut self, folder: Option<u32>) -> Option<&mut Vec<Page>> {
		match folder {
			Some(id) => self.folders.get_mut(&id).map(|folder| &mut folder.pages),
			None => Some(&mut self.pages),
		}
	}

	pub fn address_at(&self, folder: Option<u32>, index: u8) -> Option<PageAddress> {
		let page = self.pages_in(folder)?.get(index as usize)?;
		Some(PageAddress {
			folder,
			page: page.id.unwrap_or(u32::from(index)),
		})
	}

	pub fn page_index(&self, address: PageAddress) -> Option<usize> {
		let pages = self.pages_in(address.folder)?;
		match address.folder {
			Some(_) => pages.iter().position(|page| page.id == Some(address.page)),
			None => ((address.page as usize) < pages.len()).then_some(address.page as usize),
		}
	}

	pub fn page_at(&self, address: PageAddress) -> Option<&Page> {
		self.pages_in(address.folder)?.get(self.page_index(address)?)
	}

	pub fn page_at_mut(&mut self, address: PageAddress) -> Option<&mut Page> {
		let index = self.page_index(address)?;
		self.pages_in_mut(address.folder)?.get_mut(index)
	}

	pub fn all_pages(&self) -> impl Iterator<Item = &Page> {
		self.pages.iter().chain(self.folders.values().flat_map(|folder| &folder.pages))
	}

	pub fn all_pages_mut(&mut self) -> impl Iterator<Item = &mut Page> {
		self.pages.iter_mut().chain(self.folders.values_mut().flat_map(|folder| &mut folder.pages))
	}
}

/// A map of category names to a list of actions in that category.
pub static CATEGORIES: LazyLock<RwLock<HashMap<String, Category>>> = LazyLock::new(|| {
	let mut hashmap = HashMap::new();
	hashmap.insert(
		PRODUCT_NAME.to_owned(),
		Category {
			icon: None,
			actions: vec![
				serde_json::from_value(serde_json::json!(
					{
						"name": "Multi Action",
						"icon": "opendeck/multi-action.png",
						"plugin": "opendeck",
						"uuid": "opendeck.multiaction",
						"tooltip": "Execute multiple actions",
						"controllers": [ "Keypad" ],
						"states": [ { "image": "opendeck/multi-action.png" } ],
						"supported_in_multi_actions": false
					}
				))
				.unwrap(),
				serde_json::from_value(serde_json::json!(
					{
						"name": "Toggle Action",
						"icon": "opendeck/toggle-action.png",
						"plugin": "opendeck",
						"uuid": "opendeck.toggleaction",
						"tooltip": "Cycle through multiple actions",
						"controllers": [ "Keypad" ],
						"states": [ { "image": "opendeck/toggle-action.png" } ],
						"supported_in_multi_actions": false
					}
				))
				.unwrap(),
				serde_json::from_value(serde_json::json!(
					{
						"name": "Next Page",
						"icon": "opendeck/next-page.svg",
						"plugin": "opendeck",
						"uuid": "opendeck.nextpage",
						"tooltip": "Switch to the next page in this profile",
						"controllers": [ "Keypad", "Encoder" ],
						"states": [ { "image": "opendeck/next-page.svg" } ],
						"supported_in_multi_actions": true
					}
				))
				.unwrap(),
				serde_json::from_value(serde_json::json!(
					{
						"name": "Previous Page",
						"icon": "opendeck/prev-page.svg",
						"plugin": "opendeck",
						"uuid": "opendeck.prevpage",
						"tooltip": "Switch to the previous page in this profile",
						"controllers": [ "Keypad", "Encoder" ],
						"states": [ { "image": "opendeck/prev-page.svg" } ],
						"supported_in_multi_actions": true
					}
				))
				.unwrap(),
				serde_json::from_value(serde_json::json!({
					"name": "Folder",
					"icon": "opendeck/open-folder.svg",
					"plugin": "opendeck",
					"uuid": OPEN_FOLDER,
					"tooltip": "Create a folder on a key",
					"controllers": ["Keypad"],
					"states": [{"image": "opendeck/open-folder.svg"}],
					"supported_in_multi_actions": false
				}))
				.unwrap(),
				serde_json::from_value(serde_json::json!(
					{
						"name": "Go to Page",
						"icon": "opendeck/goto-page.svg",
						"plugin": "opendeck",
						"uuid": "opendeck.gotopage",
						"tooltip": "Jump directly to a specific page",
						"controllers": [ "Keypad", "Encoder" ],
						"states": [ { "image": "opendeck/goto-page.svg" } ],
						"supported_in_multi_actions": true
					}
				))
				.unwrap(),
			],
		},
	);
	RwLock::new(hashmap)
});

#[cfg(test)]
mod tests {
	use super::*;
	use std::str::FromStr;

	#[test]
	fn legacy_action_state_keeps_original_image_and_colour_is_optional() {
		let mut state: ActionState = serde_json::from_value(serde_json::json!({
			"Image": "original.svg",
			"BackgroundColour": "#AABBCC"
		}))
		.unwrap();
		assert_eq!(state.icon_colour, None);
		assert!(serde_json::to_value(&state).unwrap().get("icon_colour").is_none());

		state.icon_colour = Some("#123ABC".to_owned());
		let restored: ActionState = serde_json::from_value(serde_json::to_value(state).unwrap()).unwrap();
		assert_eq!(restored.icon_colour.as_deref(), Some("#123ABC"));
		assert_eq!(restored.image, "original.svg");
		assert_eq!(restored.background_colour, "#AABBCC");
	}

	#[test]
	fn action_context_display_and_parse_6_segments() {
		let ctx = ActionContext {
			device: "sd-123".to_owned(),
			profile: "Work/Main".to_owned(),
			page: 3,
			folder: None,
			controller: "Keypad".to_owned(),
			position: 7,
			index: 1,
		};
		let formatted = ctx.to_string();
		assert_eq!(formatted, "sd-123.Work/Main.3.Keypad.7.1");
		let parsed = ActionContext::from_str(&formatted).unwrap();
		assert_eq!(parsed, ctx);
	}

	#[test]
	fn action_context_parses_legacy_5_segments_as_page_0() {
		let parsed = ActionContext::from_str("sd-123.Default.Keypad.4.0").unwrap();
		assert_eq!(parsed.device, "sd-123");
		assert_eq!(parsed.profile, "Default");
		assert_eq!(parsed.page, 0);
		assert_eq!(parsed.controller, "Keypad");
		assert_eq!(parsed.position, 4);
		assert_eq!(parsed.index, 0);
	}

	#[test]
	fn action_context_rejects_page_out_of_bounds() {
		assert!(ActionContext::from_str("sd-123.Default.10.Keypad.0.0").is_err());
	}
}
