use openaction::*;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct OpenUrlSettings {
	down: Option<String>,
	up: Option<String>,
	anticlockwise: Option<String>,
	clockwise: Option<String>,
	browser: Option<String>,
}

impl OpenUrlSettings {
	async fn open(&self, url: Option<&str>) -> OpenActionResult<()> {
		let Some(url) = url.map(str::trim).filter(|url| !url.is_empty()) else {
			return Ok(());
		};
		if let Some(browser) = self.browser.as_deref().filter(|browser| !browser.is_empty()) {
			send_arbitrary_json(serde_json::json!({
				"event": "openUrl",
				"payload": { "url": url, "browser": browser },
			}))
			.await
		} else {
			open_url(url.to_owned()).await
		}
	}
}

pub struct OpenUrlAction;
#[async_trait]
impl Action for OpenUrlAction {
	const UUID: &'static str = "com.amansprojects.starterpack.openurl";
	type Settings = OpenUrlSettings;

	async fn key_down(
		&self,
		_instance: &Instance,
		settings: &Self::Settings,
	) -> OpenActionResult<()> {
		settings.open(settings.down.as_deref()).await
	}

	async fn key_up(
		&self,
		_instance: &Instance,
		settings: &Self::Settings,
	) -> OpenActionResult<()> {
		settings.open(settings.up.as_deref()).await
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
		_instance: &Instance,
		settings: &Self::Settings,
		ticks: i16,
		_pressed: bool,
	) -> OpenActionResult<()> {
		let input = if ticks < 0 {
			&settings.anticlockwise
		} else {
			&settings.clockwise
		};
		settings.open(input.as_deref()).await
	}
}
