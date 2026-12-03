use crate::events::outbound::settings as outbound;
use crate::shared::ActionContext;
use crate::store::profiles::{acquire_locks, acquire_locks_mut, get_instance, get_instance_mut, mark_profile_stale};

use std::io::Write;
use std::str::FromStr;

pub(crate) fn valid_plugin_id(id: &str) -> bool {
	!id.is_empty()
		&& id != "."
		&& id != ".."
		&& !id.ends_with('.')
		&& id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

pub async fn set_settings(event: super::ContextAndPayloadEvent<serde_json::Value>, from_property_inspector: bool) -> Result<(), anyhow::Error> {
	let mut locks = acquire_locks_mut().await;

	if let Some(instance) = get_instance_mut(&event.context, &mut locks).await? {
		let icon_update = from_property_inspector.then(|| crate::website_icon::changed_source(instance, &event.payload)).flatten();
		instance.settings = event.payload;
		let watch_app = instance.show_app_running && crate::app_launcher::supports(instance);
		let target = crate::app_presence::target(instance).map(str::to_owned);
		let result = outbound::did_receive_settings(instance, !from_property_inspector).await;
		if watch_app && crate::events::frontend::instances::is_active_context(&(&event.context).into(), &mut locks) {
			crate::app_presence::set_target(&event.context, target.as_deref());
		}
		result?;
		mark_profile_stale(&event.context.device, &mut locks).await?;
		if let Some(source) = icon_update {
			crate::website_icon::schedule(event.context, source);
		}
	}

	Ok(())
}

pub async fn get_settings(event: super::ContextEvent, from_property_inspector: bool) -> Result<(), anyhow::Error> {
	let locks = acquire_locks().await;

	if let Some(instance) = get_instance(&event.context, &locks).await? {
		outbound::did_receive_settings(instance, from_property_inspector).await?;
	}

	Ok(())
}

pub async fn set_global_settings(event: super::ContextAndPayloadEvent<serde_json::Value, String>, from_property_inspector: bool) -> Result<(), anyhow::Error> {
	let uuid = if from_property_inspector {
		if let Some(instance) = get_instance(&ActionContext::from_str(&event.context)?, &acquire_locks().await).await? {
			instance.action.plugin.clone()
		} else {
			return Ok(());
		}
	} else {
		event.context.clone()
	};
	if !valid_plugin_id(&uuid) {
		anyhow::bail!("invalid plugin ID");
	}

	{
		let settings_dir = crate::shared::config_dir().join("settings");
		tokio::fs::create_dir_all(&settings_dir).await?;

		let mut file = std::fs::OpenOptions::new().write(true).truncate(true).create(true).open(settings_dir.join(uuid.clone() + ".json"))?;
		file.lock()?;
		file.write_all(event.payload.to_string().as_bytes())?;
		file.sync_data()?;
		file.unlock()?;
	}

	outbound::did_receive_global_settings(&uuid, !from_property_inspector).await?;

	Ok(())
}

pub async fn get_global_settings(event: super::ContextEvent<String>, from_property_inspector: bool) -> Result<(), anyhow::Error> {
	let uuid = if from_property_inspector {
		if let Some(instance) = get_instance(&ActionContext::from_str(&event.context)?, &acquire_locks().await).await? {
			instance.action.plugin.clone()
		} else {
			return Ok(());
		}
	} else {
		event.context.clone()
	};
	if !valid_plugin_id(&uuid) {
		anyhow::bail!("invalid plugin ID");
	}

	outbound::did_receive_global_settings(&uuid, from_property_inspector).await
}
