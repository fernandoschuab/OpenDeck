use crate::shared::ActionInstance;

pub fn supports(instance: &ActionInstance) -> bool {
	cfg!(target_os = "linux")
		&& instance.action.plugin == "me.amankhanna.oadesktopentry.sdPlugin"
		&& instance.action.uuid == "me.amankhanna.oadesktopentry.launchapp"
		&& instance.context.controller == "Keypad"
		&& instance.context.index == 0
}

pub fn hold_target(instance: &ActionInstance) -> Option<&str> {
	if !instance.close_app_on_hold || !supports(instance) {
		return None;
	}
	let target = instance.settings.get("app")?.as_str()?;
	let path = std::path::Path::new(target);
	(path.is_absolute() && path.extension().is_some_and(|extension| extension == "desktop")).then_some(target)
}

#[tauri::command]
pub async fn can_close_app_windows() -> bool {
	#[cfg(target_os = "linux")]
	{
		tokio::time::timeout(std::time::Duration::from_secs(2), window_calls::available()).await.unwrap_or(false)
	}
	#[cfg(not(target_os = "linux"))]
	false
}

pub async fn close_windows(desktop_entry: &str) -> anyhow::Result<()> {
	#[cfg(target_os = "linux")]
	return tokio::time::timeout(std::time::Duration::from_secs(5), window_calls::close(desktop_entry)).await?;

	#[cfg(not(target_os = "linux"))]
	{
		let _ = desktop_entry;
		anyhow::bail!("Closing app windows is available on Linux")
	}
}

#[cfg(target_os = "linux")]
mod window_calls {
	use std::path::Path;

	use anyhow::{Context, Result};
	use serde::Deserialize;
	use zbus::{Connection, Proxy};

	const SERVICE: &str = "org.gnome.Shell";
	const PATH: &str = "/org/gnome/Shell/Extensions/Windows";
	const INTERFACE: &str = "org.gnome.Shell.Extensions.Windows";

	#[derive(Deserialize)]
	struct Window {
		id: u32,
		wm_class: Option<String>,
	}

	pub async fn available() -> bool {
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

	fn startup_window_class(entry: &str) -> Option<&str> {
		entry
			.lines()
			.map(str::trim)
			.skip_while(|line| *line != "[Desktop Entry]")
			.skip(1)
			.take_while(|line| !line.starts_with('['))
			.find_map(|line| line.strip_prefix("StartupWMClass="))
			.map(str::trim)
			.filter(|class| !class.is_empty())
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
		let startup_class = startup_window_class(&entry);

		let connection = Connection::session().await?;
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
		fn recognizes_window_calls_in_dbus_introspection_xml() {
			let xml = r#"<!DOCTYPE node PUBLIC "-//freedesktop//DTD D-BUS Object Introspection 1.0//EN" "http://www.freedesktop.org/standards/dbus/1.0/introspect.dtd">
<node><interface name="org.gnome.Shell.Extensions.Windows"><method name="List"/><method name="Close"/></interface></node>"#;
			assert!(supports_window_calls(xml));
			assert!(!supports_window_calls(&xml.replace("name=\"Close\"", "name=\"Other\"")));
		}

		#[test]
		fn matches_only_the_desktop_id_or_main_group_startup_class() {
			let entry = "[Desktop Entry]\nStartupWMClass=ZedEditor\n[Desktop Action New]\nStartupWMClass=OtherApp\n";
			let class = startup_window_class(entry);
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
