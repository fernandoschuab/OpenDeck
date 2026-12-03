use std::sync::LazyLock;

use openaction::*;

use enigo::{
	Enigo, Key, Settings,
	agent::{Agent, Token},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value::Null, json};
use tokio::sync::Mutex;

static ENIGO: LazyLock<Mutex<Option<Enigo>>> = LazyLock::new(|| Mutex::new(Option::None));

fn parse_sequence(source: &str) -> Result<Vec<Token>, ron::error::SpannedError> {
	if source.trim().is_empty() {
		return Ok(Vec::new());
	}
	ron::from_str(source)
}

// Read the variants from the compiled Enigo deserializer so platform-specific
// keys and newly added keys are reflected in the inspector automatically.
fn named_keys() -> Vec<String> {
	struct KeyVariants<'a>(&'a mut &'static [&'static str]);
	impl<'de> serde::Deserializer<'de> for KeyVariants<'_> {
		type Error = serde::de::value::Error;

		fn deserialize_any<V: serde::de::Visitor<'de>>(
			self,
			_: V,
		) -> Result<V::Value, Self::Error> {
			Err(serde::de::Error::custom("expected enum metadata"))
		}

		fn deserialize_enum<V: serde::de::Visitor<'de>>(
			self,
			_: &'static str,
			variants: &'static [&'static str],
			visitor: V,
		) -> Result<V::Value, Self::Error> {
			*self.0 = variants;
			self.deserialize_any(visitor)
		}

		serde::forward_to_deserialize_any! {
			bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes
			byte_buf option unit unit_struct newtype_struct seq tuple tuple_struct map
			struct identifier ignored_any
		}
	}

	let mut variants: &'static [&'static str] = &[];
	let _ = Key::deserialize(KeyVariants(&mut variants));
	let mut names: Vec<_> = variants
		.iter()
		.filter_map(|name| serde_json::from_value::<Key>(json!(name)).ok())
		.filter_map(|key| serde_json::to_value(key).ok()?.as_str().map(str::to_owned))
		.collect();
	names.sort_unstable();
	names.dedup();
	names
}

#[derive(Deserialize)]
#[serde(tag = "operation", rename_all = "lowercase")]
enum EditorOperation {
	Keys,
	Parse { source: String },
	Format { tokens: Vec<Token> },
}

impl EditorOperation {
	fn run(self) -> anyhow::Result<serde_json::Value> {
		match self {
			Self::Keys => Ok(json!(named_keys())),
			Self::Parse { source } => Ok(serde_json::to_value(parse_sequence(&source)?)?),
			Self::Format { tokens } => Ok(json!(ron::ser::to_string_pretty(
				&tokens,
				Default::default()
			)?)),
		}
	}
}

async fn execute_input(value: Option<String>) -> Result<(), anyhow::Error> {
	let Some(value) = value else {
		return Ok(());
	};
	if value.trim().is_empty() {
		return Ok(());
	}

	let mut enigo_guard = ENIGO.lock().await;
	#[cfg(target_os = "linux")]
	let runtime_handle = tokio::runtime::Handle::current();
	std::thread::spawn(move || -> Result<(), anyhow::Error> {
		if enigo_guard.is_none() {
			#[cfg(target_os = "linux")]
			{
				let mut settings = crate::current_settings().write().unwrap();

				let enigo = Enigo::new(&Settings {
					restore_token: settings.enigo_restore_token.clone(),
					..Default::default()
				})?;

				if let Some(token) = enigo.restore_token() {
					settings.enigo_restore_token = Some(token);
					runtime_handle.spawn(set_global_settings(settings.clone()));
				}

				enigo_guard.replace(enigo);
			}

			#[cfg(not(target_os = "linux"))]
			{
				enigo_guard.replace(Enigo::new(&Settings::default())?);
			}
		}
		let enigo = enigo_guard.as_mut().unwrap();
		let tokens = parse_sequence(&value)?;
		for token in tokens {
			enigo.execute(&token)?;
		}
		Ok(())
	})
	.join()
	.map_err(|_| anyhow::anyhow!("input simulation thread panicked"))??;

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn existing_ron_and_all_tokens_round_trip_through_the_editor() {
		let legacy = r#"
			// Common operations use aliases and default arguments.
			[t("Olá, \"Deck\"!\n"), k(ctrl,p), k(uni('ç')), k(ctrl,r),
			 k(Other(65535), Release), r(65535), b(l), m(-2147483648,2147483647,r),
			 s(5), ss(-2,h), l(20,40), d(1920,1080)]
		"#;
		let tokens = parse_sequence(legacy).unwrap();
		let json_tokens = EditorOperation::Parse {
			source: legacy.into(),
		}
		.run()
		.unwrap();
		let format = json!({ "id": 4, "operation": "format", "tokens": json_tokens });
		let ron = serde_json::from_value::<EditorOperation>(format)
			.unwrap()
			.run()
			.unwrap();
		assert_eq!(parse_sequence(ron.as_str().unwrap()).unwrap(), tokens);
		assert_eq!(tokens.len(), 12);
	}

	#[test]
	fn empty_and_invalid_sources_are_distinct() {
		assert!(parse_sequence(" \n").unwrap().is_empty());
		assert!(parse_sequence("[Text(").is_err());
	}

	#[test]
	fn editor_uses_available_named_keys() {
		let names = named_keys();
		for name in ["Control", "Shift", "Alt", "Meta", "Return"] {
			assert!(names.iter().any(|key| key == name), "missing {name}");
		}
		assert!(!names.iter().any(|key| key == "Unicode" || key == "Other"));
		assert!(names.windows(2).all(|pair| pair[0] < pair[1]));
	}
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct InputSimulationSettings {
	down: Option<String>,
	up: Option<String>,
	anticlockwise: Option<String>,
	clockwise: Option<String>,
}

pub struct InputSimulationAction;
#[async_trait]
impl Action for InputSimulationAction {
	const UUID: &'static str = "com.amansprojects.starterpack.inputsimulation";
	type Settings = InputSimulationSettings;

	async fn send_to_plugin(
		&self,
		instance: &Instance,
		_settings: &Self::Settings,
		payload: &serde_json::Value,
	) -> OpenActionResult<()> {
		let Some(message) = payload.get("inputSimulationEditor") else {
			return Ok(());
		};
		let Some(id) = message.get("id").and_then(serde_json::Value::as_u64) else {
			return Ok(());
		};
		let result = serde_json::from_value::<EditorOperation>(message.clone())
			.map_err(anyhow::Error::from)
			.and_then(EditorOperation::run);
		let response = match result {
			Ok(value) => json!({ "id": id, "value": value }),
			Err(error) => json!({ "id": id, "error": error.to_string() }),
		};
		instance
			.send_to_property_inspector(json!({ "inputSimulationEditor": response }))
			.await
	}

	async fn key_down(
		&self,
		instance: &Instance,
		settings: &Self::Settings,
	) -> OpenActionResult<()> {
		if let Err(error) = execute_input(settings.down.clone()).await {
			log::warn!("Failed to simulate input: {error}");
			instance
				.send_to_property_inspector(json!({ "error": error.to_string() }))
				.await?;
		} else if settings.down.as_ref().is_some_and(|x| !x.trim().is_empty()) {
			instance
				.send_to_property_inspector(json!({ "error": Null }))
				.await?;
		}
		Ok(())
	}

	async fn key_up(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
		if let Err(error) = execute_input(settings.up.clone()).await {
			log::warn!("Failed to simulate input: {error}");
			instance
				.send_to_property_inspector(json!({ "error": error.to_string() }))
				.await?;
		} else if settings.up.as_ref().is_some_and(|x| !x.trim().is_empty()) {
			instance
				.send_to_property_inspector(json!({ "error": Null }))
				.await?;
		}
		Ok(())
	}

	async fn dial_down(
		&self,
		instance: &Instance,
		settings: &Self::Settings,
	) -> OpenActionResult<()> {
		self.key_down(instance, settings).await
	}

	async fn dial_up(
		&self,
		instance: &Instance,
		settings: &Self::Settings,
	) -> OpenActionResult<()> {
		self.key_up(instance, settings).await
	}

	async fn dial_rotate(
		&self,
		instance: &Instance,
		settings: &Self::Settings,
		ticks: i16,
		_pressed: bool,
	) -> OpenActionResult<()> {
		let input = if ticks < 0 {
			&settings.anticlockwise
		} else {
			&settings.clockwise
		};
		for _ in 0..ticks.abs() {
			if let Err(error) = execute_input(input.clone()).await {
				log::warn!("Failed to simulate input: {error}");
				instance
					.send_to_property_inspector(json!({ "error": error.to_string() }))
					.await?;
			} else if input.as_ref().is_some_and(|x| !x.trim().is_empty()) {
				instance
					.send_to_property_inspector(json!({ "error": Null }))
					.await?;
			}
		}
		Ok(())
	}
}
