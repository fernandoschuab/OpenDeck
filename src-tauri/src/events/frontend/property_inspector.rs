use super::Error;

use crate::shared::ActionContext;

use tauri::command;

#[command]
pub async fn make_info(plugin: String, action: Option<String>) -> Result<crate::plugins::info_param::Info, Error> {
	let manifest = crate::plugins::manifest::read_manifest(&crate::shared::config_dir().join("plugins").join(&plugin))?;
	let mut info = crate::plugins::info_param::make_info(plugin.clone(), manifest.version, false).await;
	if plugin == crate::profile_picker::STARTERPACK && action.as_deref() == Some(crate::website_icon::OPEN_URL) {
		info.openDeckBrowsers = Some(crate::browser::choices().await);
	}
	Ok(info)
}

#[command]
pub async fn switch_property_inspector(old: Option<ActionContext>, new: Option<ActionContext>) {
	if let Some(context) = old {
		let _ = crate::events::outbound::property_inspector::property_inspector_did_appear(context, "propertyInspectorDidDisappear").await;
	}
	if let Some(context) = new {
		let _ = crate::events::outbound::property_inspector::property_inspector_did_appear(context, "propertyInspectorDidAppear").await;
	}
}

#[command]
pub async fn open_url(url: String) -> Result<(), Error> {
	if let Err(error) = open::that_detached(url) {
		return Err(anyhow::Error::from(error).into());
	}
	Ok(())
}
