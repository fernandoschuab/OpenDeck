use crate::shared::ActionInstance;

pub fn supports(instance: &ActionInstance) -> bool {
	cfg!(target_os = "linux")
		&& instance.action.plugin == "me.amankhanna.oadesktopentry.sdPlugin"
		&& instance.action.uuid == "me.amankhanna.oadesktopentry.launchapp"
		&& instance.context.controller == "Keypad"
		&& instance.context.index == 0
}

pub fn hold_target(instance: &ActionInstance) -> Option<&str> {
	if !instance.close_app_on_hold {
		return None;
	}
	desktop_target(instance)
}

pub fn desktop_target(instance: &ActionInstance) -> Option<&str> {
	if !supports(instance) {
		return None;
	}
	let target = instance.settings.get("app")?.as_str()?;
	let path = std::path::Path::new(target);
	(path.is_absolute() && path.extension().is_some_and(|extension| extension == "desktop")).then_some(target)
}

#[cfg(target_os = "linux")]
pub(crate) use linux::{desktop_entry_value, focused_window};

#[tauri::command]
pub async fn can_close_app_windows() -> bool {
	#[cfg(target_os = "linux")]
	{
		tokio::time::timeout(std::time::Duration::from_secs(2), linux::window_calls_available()).await.unwrap_or(false)
	}
	#[cfg(not(target_os = "linux"))]
	false
}

pub async fn close_app(desktop_entry: &str) -> anyhow::Result<()> {
	#[cfg(target_os = "linux")]
	return tokio::time::timeout(std::time::Duration::from_secs(5), linux::close(desktop_entry)).await?;

	#[cfg(not(target_os = "linux"))]
	{
		let _ = desktop_entry;
		anyhow::bail!("Closing app windows is available on Linux")
	}
}

#[cfg(target_os = "linux")]
mod linux {
	use std::collections::HashMap;
	use std::path::Path;

	use anyhow::{Context, Result};
	use serde::Deserialize;
	use zbus::fdo::{DBusProxy, Error};
	use zbus::zvariant::Value;
	use zbus::{Connection, Proxy};

	const SERVICE: &str = "org.gnome.Shell";
	const PATH: &str = "/org/gnome/Shell/Extensions/Windows";
	const INTERFACE: &str = "org.gnome.Shell.Extensions.Windows";
	static FOCUS_BUS: tokio::sync::OnceCell<Connection> = tokio::sync::OnceCell::const_new();

	#[derive(Deserialize)]
	struct Window {
		id: u32,
		wm_class: Option<String>,
	}

	pub async fn focused_window() -> Option<(String, std::path::PathBuf)> {
		#[derive(Deserialize)]
		struct FocusWindow {
			wm_class: Option<String>,
			#[serde(default)]
			focus: bool,
			#[serde(default)]
			pid: i64,
		}
		let connection = FOCUS_BUS.get_or_try_init(Connection::session).await.ok()?;
		let proxy = Proxy::new(connection, SERVICE, PATH, INTERFACE).await.ok()?;
		let list: String = proxy.call("List", &()).await.ok()?;
		let window = serde_json::from_str::<Vec<FocusWindow>>(&list).ok()?.into_iter().find(|window| window.focus)?;
		let executable = tokio::fs::read_link(format!("/proc/{}/exe", window.pid)).await.unwrap_or_default();
		Some((window.wm_class?, executable))
	}

	pub async fn window_calls_available() -> bool {
		let Ok(connection) = Connection::session().await else { return false };
		let Ok(proxy) = Proxy::new(&connection, SERVICE, PATH, "org.freedesktop.DBus.Introspectable").await else {
			return false;
		};
		let Ok(xml) = proxy.call::<_, _, String>("Introspect", &()).await else { return false };
		supports_window_calls(&xml)
	}

	fn supports_window_calls(xml: &str) -> bool {
		let options = roxmltree::ParsingOptions {
			allow_dtd: true,
			..Default::default()
		};
		roxmltree::Document::parse_with_options(xml, options).is_ok_and(|doc| {
			doc.descendants()
				.filter(|node| node.has_tag_name("interface") && node.attribute("name") == Some(INTERFACE))
				.any(|interface| {
					["List", "Close"]
						.iter()
						.all(|method| interface.children().any(|node| node.has_tag_name("method") && node.attribute("name") == Some(method)))
				})
		})
	}

	pub(crate) fn desktop_entry_value<'a>(entry: &'a str, key: &str) -> Option<&'a str> {
		entry
			.lines()
			.map(str::trim)
			.skip_while(|line| *line != "[Desktop Entry]")
			.skip(1)
			.take_while(|line| !line.starts_with('['))
			.filter_map(|line| line.split_once('='))
			.find_map(|(name, value)| (name.trim() == key).then_some(value))
			.map(str::trim)
			.filter(|class| !class.is_empty())
	}

	fn supports_native_quit(entry: &str) -> bool {
		desktop_entry_value(entry, "DBusActivatable") == Some("true") && desktop_entry_value(entry, "Actions").is_some_and(|actions| actions.split(';').any(|action| action.trim() == "quit"))
	}

	async fn activate_quit(connection: &Connection, app_id: &str) -> Result<()> {
		let bus = DBusProxy::new(connection).await?;
		// Address the running instance so a hold cannot start the application.
		let owner = match bus.get_name_owner(app_id.try_into()?).await {
			Ok(owner) => owner,
			Err(Error::NameHasNoOwner(_)) => return Ok(()),
			Err(error) => return Err(error.into()),
		};
		let object = format!("/{}", app_id.replace('.', "/").replace('-', "_"));
		let app = Proxy::new(connection, owner.as_str(), object.as_str(), "org.freedesktop.Application").await?;
		let parameters: Vec<Value<'_>> = Vec::new();
		let platform_data: HashMap<&str, Value<'_>> = HashMap::new();
		app.call::<_, _, ()>("ActivateAction", &("quit", parameters, platform_data)).await?;
		Ok(())
	}

	impl Window {
		fn matches(&self, desktop_id: &str, startup_class: Option<&str>) -> bool {
			self.wm_class
				.as_deref()
				.is_some_and(|class| class.eq_ignore_ascii_case(desktop_id) || startup_class.is_some_and(|startup_class| class.eq_ignore_ascii_case(startup_class)))
		}
	}

	pub async fn close(desktop_entry: &str) -> Result<()> {
		let desktop_id = Path::new(desktop_entry).file_stem().and_then(|name| name.to_str()).context("Invalid desktop entry")?;
		let entry = tokio::fs::read_to_string(desktop_entry).await?;
		let connection = Connection::session().await?;
		if supports_native_quit(&entry) {
			return activate_quit(&connection, desktop_id).await;
		}
		let startup_class = desktop_entry_value(&entry, "StartupWMClass");
		let proxy = Proxy::new(&connection, SERVICE, PATH, INTERFACE).await?;
		let list: String = proxy.call("List", &()).await.context("Window Calls is unavailable")?;
		let windows: Vec<Window> = serde_json::from_str(&list)?;
		for window in windows.iter().filter(|window| window.matches(desktop_id, startup_class)) {
			proxy.call::<_, _, ()>("Close", &(window.id,)).await?;
		}
		Ok(())
	}

	#[cfg(test)]
	mod tests {
		use super::*;

		#[test]
		fn native_quit_requires_an_advertised_dbus_action() {
			assert!(supports_native_quit("[Desktop Entry]\nDBusActivatable=true\nActions=open;quit;\n[Desktop Action quit]\n"));
			assert!(!supports_native_quit("[Desktop Entry]\nDBusActivatable=false\nActions=quit;\n"));
			assert!(!supports_native_quit(
				"[Desktop Entry]\nDBusActivatable=true\nActions=quit-all;\n[Desktop Action quit]\nActions=quit;\n"
			));
		}

		#[test]
		fn recognizes_window_calls_in_dbus_introspection_xml() {
			let xml = r#"<!DOCTYPE node PUBLIC "-//freedesktop//DTD D-BUS Object Introspection 1.0//EN" "http://www.freedesktop.org/standards/dbus/1.0/introspect.dtd">
<node><interface name="org.gnome.Shell.Extensions.Windows"><method name="List"/><method name="Close"/></interface></node>"#;
			assert!(supports_window_calls(xml));
			assert!(!supports_window_calls(&xml.replace("name=\"Close\"", "name=\"Other\"")));
		}

		#[test]
		fn matches_only_the_desktop_id_or_main_group_startup_class() {
			let entry = "[Desktop Entry]\nStartupWMClass=ZedEditor\n[Desktop Action New]\nStartupWMClass=OtherApp\n";
			let class = desktop_entry_value(entry, "StartupWMClass");
			let windows = ["dev.zed.Zed", "zededitor", "dev.zed.Zed-Preview", "OtherApp"];
			let matches = windows.map(|name| {
				Window {
					id: 1,
					wm_class: Some(name.to_owned()),
				}
				.matches("dev.zed.Zed", class)
			});
			assert_eq!(matches, [true, true, false, false]);
			assert!(!Window { id: 2, wm_class: None }.matches("dev.zed.Zed", class));
		}
	}
}
