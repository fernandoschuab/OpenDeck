use std::path::Path;
use std::sync::RwLock;

#[derive(Clone, serde::Serialize)]
pub struct ApplicationChoice {
	pub id: String,
	pub name: String,
}

struct InstalledApp {
	choice: ApplicationChoice,
	desktop_id: String,
	window_class: String,
	executable: String,
}

static INSTALLED: RwLock<Vec<InstalledApp>> = RwLock::new(Vec::new());

pub async fn refresh() {
	#[cfg(target_os = "linux")]
	if let Ok(apps) = tokio::task::spawn_blocking(installed_apps).await {
		*INSTALLED.write().unwrap() = apps;
	}
}

#[cfg(target_os = "linux")]
fn installed_apps() -> Vec<InstalledApp> {
	use gio::prelude::*;
	let mut apps: Vec<_> = gio::AppInfo::all()
		.into_iter()
		.filter(|app| app.should_show())
		.filter_map(|app| {
			let info = app.downcast::<gio::DesktopAppInfo>().ok()?;
			let id = info.id()?.to_string();
			let desktop_id = id.strip_suffix(".desktop")?.to_ascii_lowercase();
			let name = info.display_name().to_string();
			if desktop_id == "opendeck" {
				return None;
			}
			let executable = info.executable().file_name().and_then(|name| name.to_str()).unwrap_or_default().to_ascii_lowercase();
			let executable = if matches!(executable.as_str(), "flatpak" | "env" | "sh" | "bash" | "gio" | "xdg-open") {
				String::new()
			} else {
				executable
			};
			Some(InstalledApp {
				choice: ApplicationChoice { id: format!("desktop:{id}"), name },
				desktop_id,
				window_class: info.startup_wm_class().unwrap_or_default().to_ascii_lowercase(),
				executable,
			})
		})
		.collect();
	apps.sort_by(|a, b| a.choice.name.to_lowercase().cmp(&b.choice.name.to_lowercase()).then_with(|| a.choice.id.cmp(&b.choice.id)));
	apps
}

fn choose_app<'a>(apps: &'a [InstalledApp], name: &str, executable: &Path) -> Option<&'a InstalledApp> {
	let name = name.to_ascii_lowercase();
	let class = name.strip_suffix(".desktop").unwrap_or(&name);
	let executable = executable.file_name().and_then(|value| value.to_str()).unwrap_or_default().to_ascii_lowercase();
	let mut ranked = apps.iter().filter_map(|app| {
		let rank = if app.desktop_id == name || app.desktop_id == class {
			3
		} else if !class.is_empty() && app.window_class == class {
			2
		} else if app.choice.name.eq_ignore_ascii_case(&name) || (!app.executable.is_empty() && (app.executable == executable || app.executable == class)) {
			1
		} else {
			return None;
		};
		Some((rank, app))
	});
	let (mut best_rank, mut best) = ranked.next()?;
	let mut ambiguous = false;
	for (rank, app) in ranked {
		if rank > best_rank {
			(best_rank, best, ambiguous) = (rank, app, false);
		} else if rank == best_rank {
			ambiguous = true;
		}
	}
	(!ambiguous).then_some(best)
}

pub fn desktop_key(name: &str, executable: &Path) -> Option<String> {
	choose_app(&INSTALLED.read().unwrap(), name, executable).map(|app| app.choice.id.clone())
}

pub fn choices(observed: &[String]) -> Vec<ApplicationChoice> {
	let apps = INSTALLED.read().unwrap();
	let mut choices: Vec<_> = apps.iter().map(|app| app.choice.clone()).collect();
	choices.extend(
		observed
			.iter()
			.filter(|name| choose_app(&apps, name, Path::new("")).is_none())
			.map(|name| ApplicationChoice { id: name.clone(), name: name.clone() }),
	);
	choices
}

#[cfg(test)]
mod tests {
	use super::*;

	fn app(id: &str, name: &str, class: &str, executable: &str) -> InstalledApp {
		InstalledApp {
			choice: ApplicationChoice {
				id: format!("desktop:{id}.desktop"),
				name: name.to_owned(),
			},
			desktop_id: id.to_ascii_lowercase(),
			window_class: class.to_ascii_lowercase(),
			executable: executable.to_ascii_lowercase(),
		}
	}

	#[test]
	fn resolves_desktop_id_and_telegram_window_class() {
		let apps = [app("org.telegram.desktop", "Telegram", "TelegramDesktop", "Telegram"), app("other", "Telegram", "Other", "other")];
		for title in ["TelegramDesktop", "org.telegram.desktop", "org.telegram.desktop.desktop"] {
			assert_eq!(choose_app(&apps, title, Path::new("")).unwrap().choice.id, "desktop:org.telegram.desktop.desktop");
		}
		assert!(choose_app(&apps, "Telegram", Path::new("")).is_none());
	}
}
