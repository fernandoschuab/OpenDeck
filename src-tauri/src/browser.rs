use crate::application_catalog::ApplicationChoice;

pub async fn choices() -> Vec<ApplicationChoice> {
	tokio::task::spawn_blocking(available).await.unwrap_or_default()
}

#[cfg(target_os = "linux")]
fn available() -> Vec<ApplicationChoice> {
	use gio::prelude::*;

	let mut browsers = Vec::new();
	for scheme in ["x-scheme-handler/https", "x-scheme-handler/http"] {
		for app in gio::AppInfo::all_for_type(scheme) {
			let Some(id) = app.id() else { continue };
			let browser = app.supported_types().iter().any(|kind| kind == "text/html")
				|| app
					.downcast_ref::<gio::DesktopAppInfo>()
					.and_then(|app| app.categories())
					.is_some_and(|categories| categories.split(';').any(|category| category == "WebBrowser"));
			if browser && app.supports_uris() && !browsers.iter().any(|choice: &ApplicationChoice| choice.id == id.as_str()) {
				browsers.push(ApplicationChoice {
					id: id.to_string(),
					name: app.display_name().to_string(),
				});
			}
		}
	}
	browsers.sort_by_cached_key(|choice| choice.name.to_lowercase());
	browsers
}

#[cfg(any(target_os = "macos", windows))]
fn available() -> Vec<ApplicationChoice> {
	native_browsers().into_iter().map(|(id, name, _)| ApplicationChoice { id: id.into(), name: name.into() }).collect()
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn available() -> Vec<ApplicationChoice> {
	Vec::new()
}

#[cfg(target_os = "macos")]
fn native_browsers() -> Vec<(&'static str, &'static str, std::path::PathBuf)> {
	let directories = [
		Some("/Applications".into()),
		Some("/System/Applications".into()),
		std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join("Applications")),
	];
	[
		("brave", "Brave", "Brave Browser.app"),
		("chrome", "Google Chrome", "Google Chrome.app"),
		("chromium", "Chromium", "Chromium.app"),
		("edge", "Microsoft Edge", "Microsoft Edge.app"),
		("firefox", "Firefox", "Firefox.app"),
		("opera", "Opera", "Opera.app"),
		("safari", "Safari", "Safari.app"),
		("vivaldi", "Vivaldi", "Vivaldi.app"),
	]
	.into_iter()
	.filter_map(|(id, name, bundle)| {
		let path = directories.iter().flatten().map(|root| root.join(bundle)).find(|path| path.is_dir())?;
		Some((id, name, path))
	})
	.collect()
}

#[cfg(windows)]
fn native_browsers() -> Vec<(&'static str, &'static str, std::path::PathBuf)> {
	let directories = ["LOCALAPPDATA", "ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"];
	[
		("brave", "Brave", "BraveSoftware/Brave-Browser/Application/brave.exe"),
		("chrome", "Google Chrome", "Google/Chrome/Application/chrome.exe"),
		("chromium", "Chromium", "Chromium/Application/chrome.exe"),
		("edge", "Microsoft Edge", "Microsoft/Edge/Application/msedge.exe"),
		("firefox", "Firefox", "Mozilla Firefox/firefox.exe"),
		("opera", "Opera", "Programs/Opera/launcher.exe"),
		("vivaldi", "Vivaldi", "Vivaldi/Application/vivaldi.exe"),
	]
	.into_iter()
	.filter_map(|(id, name, executable)| {
		let path = directories
			.iter()
			.filter_map(std::env::var_os)
			.map(|root| std::path::PathBuf::from(root).join(executable))
			.find(|path| path.is_file())?;
		Some((id, name, path))
	})
	.collect()
}

pub fn open(url: &str, browser: Option<&str>) -> anyhow::Result<()> {
	if let Some(id) = browser.filter(|id| !id.is_empty())
		&& reqwest::Url::parse(url).is_ok_and(|url| matches!(url.scheme(), "https" | "http"))
	{
		match open_selected(url, id) {
			Ok(()) => return Ok(()),
			Err(error) => log::warn!("Cannot open selected browser {id}: {error}; using the system default"),
		}
	}
	open::that_detached(url)?;
	Ok(())
}

#[cfg(target_os = "linux")]
fn open_selected(url: &str, id: &str) -> anyhow::Result<()> {
	use gio::prelude::*;

	anyhow::ensure!(available().iter().any(|browser| browser.id == id), "browser is unavailable");
	let app = gio::DesktopAppInfo::new(id).ok_or_else(|| anyhow::anyhow!("browser is unavailable"))?;
	app.launch_uris(&[url], gio::AppLaunchContext::NONE)?;
	Ok(())
}

#[cfg(any(target_os = "macos", windows))]
fn open_selected(url: &str, id: &str) -> anyhow::Result<()> {
	let (_, _, path) = native_browsers()
		.into_iter()
		.find(|(name, _, _)| *name == id)
		.ok_or_else(|| anyhow::anyhow!("browser is unavailable"))?;
	#[cfg(target_os = "macos")]
	open::with_detached(url, path.to_string_lossy().into_owned())?;
	#[cfg(windows)]
	std::process::Command::new(path).arg(url).spawn()?;
	Ok(())
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn open_selected(_: &str, _: &str) -> anyhow::Result<()> {
	anyhow::bail!("browser selection is unavailable")
}
