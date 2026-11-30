use crate::shared::{ActionContext, ActionInstance};

pub fn target(instance: &ActionInstance) -> Option<&str> {
	instance.show_app_running.then(|| crate::app_launcher::desktop_target(instance)).flatten()
}

#[tauri::command]
pub fn get_running_app_keys() -> Vec<String> {
	#[cfg(target_os = "linux")]
	return linux::snapshot();
	#[cfg(not(target_os = "linux"))]
	Vec::new()
}

pub fn set_target(context: &ActionContext, target: Option<&str>) {
	#[cfg(target_os = "linux")]
	linux::set_target(context, target);
	#[cfg(not(target_os = "linux"))]
	let _ = (context, target);
}

#[cfg(target_os = "linux")]
pub use linux::{refresh_processes, start, watches_processes};

#[cfg(not(target_os = "linux"))]
pub fn start() {}

#[cfg(target_os = "linux")]
mod linux {
	use super::ActionContext;
	use crate::app_launcher::desktop_entry_value;
	use std::collections::{HashMap, HashSet};
	use std::path::{Path, PathBuf};
	use std::sync::{LazyLock, Mutex};
	use std::time::Duration;

	use futures::StreamExt;
	use sysinfo::{ProcessStatus, System};
	use tauri::Emitter;
	use tokio::sync::Notify;
	use zbus::Connection;
	use zbus::fdo::DBusProxy;
	use zbus::names::WellKnownName;

	#[derive(Default)]
	struct Registry {
		keys: HashMap<ActionContext, String>,
		apps: HashMap<String, App>,
		running_keys: HashSet<String>,
	}

	struct App {
		source: Source,
		running: bool,
	}

	enum Source {
		Bus(String),
		Process(Option<PathBuf>),
		Unavailable,
	}

	static REGISTRY: LazyLock<Mutex<Registry>> = LazyLock::new(|| Mutex::new(Registry::default()));
	static BUS_CHANGED: Notify = Notify::const_new();

	pub fn snapshot() -> Vec<String> {
		REGISTRY.lock().unwrap().running_keys.iter().cloned().collect()
	}

	fn publish(registry: &mut Registry) {
		let running = registry
			.keys
			.iter()
			.filter(|(_, path)| registry.apps.get(*path).is_some_and(|app| app.running))
			.map(|(context, _)| context.to_string())
			.collect();
		if running != registry.running_keys {
			registry.running_keys = running;
			if let Some(app) = crate::APP_HANDLE.get() {
				let _ = app.emit("running_app_keys", &registry.running_keys);
			}
		}
	}

	fn executable(entry: &str) -> Option<PathBuf> {
		let program = desktop_entry_value(entry, "TryExec").or_else(|| {
			let command = desktop_entry_value(entry, "Exec")?;
			match command.strip_prefix('"') {
				Some(quoted) => quoted.split_once('"').map(|(program, _)| program),
				None => command.split_whitespace().next(),
			}
		})?;
		let program = Path::new(program);
		let path = if program.is_absolute() {
			program.canonicalize().ok()?
		} else {
			std::env::split_paths(&std::env::var_os("PATH")?)
				.map(|dir| dir.join(program))
				.find(|candidate| candidate.is_file())?
				.canonicalize()
				.ok()?
		};
		let name = path.file_name()?.to_str()?;
		(!matches!(name, "env" | "sh" | "bash" | "dash" | "zsh" | "fish" | "flatpak" | "gtk-launch" | "gio" | "xdg-open")).then_some(path)
	}

	fn app_source(desktop: &str, entry: &str) -> Source {
		if desktop_entry_value(entry, "DBusActivatable") == Some("true")
			&& let Some(id) = Path::new(desktop).file_stem().and_then(|stem| stem.to_str())
			&& WellKnownName::try_from(id).is_ok()
		{
			return Source::Bus(id.to_owned());
		}
		Source::Process(executable(entry))
	}

	pub fn set_target(context: &ActionContext, target: Option<&str>) {
		let mut registry = REGISTRY.lock().unwrap();
		if registry.keys.get(context).map(String::as_str) == target {
			return;
		}
		let mut bus_changed = false;
		if let Some(target) = target {
			registry.keys.insert(context.clone(), target.to_owned());
			registry.apps.entry(target.to_owned()).or_insert_with(|| {
				let source = if Path::new(target).is_file() {
					std::fs::read_to_string(target).map(|entry| app_source(target, &entry)).unwrap_or(Source::Unavailable)
				} else {
					Source::Unavailable
				};
				bus_changed = matches!(source, Source::Bus(_));
				App { source, running: false }
			});
		} else {
			registry.keys.remove(context);
		}
		let Registry { keys, apps, .. } = &mut *registry;
		apps.retain(|path, app| {
			let used = keys.values().any(|key| key == path);
			bus_changed |= !used && matches!(app.source, Source::Bus(_));
			used
		});
		publish(&mut registry);
		if bus_changed {
			BUS_CHANGED.notify_one();
		}
	}

	pub fn watches_processes() -> bool {
		REGISTRY.lock().unwrap().apps.values().any(|app| matches!(app.source, Source::Process(_)))
	}

	pub fn refresh_processes(system: &System) {
		let mut executables = HashSet::new();
		let mut desktop_files = HashSet::new();
		for process in system.processes().values().filter(|process| !matches!(process.status(), ProcessStatus::Zombie | ProcessStatus::Dead)) {
			executables.extend(process.exe());
			desktop_files.extend(process.environ().iter().filter_map(|value| value.to_str()?.strip_prefix("GIO_LAUNCHED_DESKTOP_FILE=")));
		}
		let mut registry = REGISTRY.lock().unwrap();
		let mut changed = false;
		for (path, app) in &mut registry.apps {
			if let Source::Process(executable) = &app.source {
				let running = desktop_files.contains(path.as_str()) || executable.as_deref().is_some_and(|exe| executables.contains(exe));
				changed |= app.running != running;
				app.running = running;
			}
		}
		if changed {
			publish(&mut registry);
		}
	}

	fn watches_bus() -> bool {
		REGISTRY.lock().unwrap().apps.values().any(|app| matches!(app.source, Source::Bus(_)))
	}

	fn update_bus(mut running: impl FnMut(&str) -> Option<bool>) {
		let mut registry = REGISTRY.lock().unwrap();
		let mut changed = false;
		for app in registry.apps.values_mut() {
			if let Source::Bus(id) = &app.source
				&& let Some(running) = running(id)
			{
				changed |= app.running != running;
				app.running = running;
			}
		}
		if changed {
			publish(&mut registry);
		}
	}

	async fn watch_bus() -> zbus::Result<()> {
		let connection = Connection::session().await?;
		let bus = DBusProxy::new(&connection).await?;
		let mut changes = bus.receive_name_owner_changed().await?;
		while watches_bus() {
			let names = bus.list_names().await?;
			let names: HashSet<&str> = names.iter().map(|name| name.as_str()).collect();
			update_bus(|id| Some(names.contains(id)));
			loop {
				tokio::select! {
					_ = BUS_CHANGED.notified() => break,
					signal = changes.next() => {
						let Some(signal) = signal else { return Ok(()) };
						if let Ok(args) = signal.args() {
							let name = args.name().as_str();
							if !name.starts_with(':') {
								update_bus(|id| (id == name).then(|| args.new_owner().is_some()));
							}
						}
					}
				}
			}
		}
		Ok(())
	}

	pub fn start() {
		tokio::spawn(async {
			loop {
				if !watches_bus() {
					BUS_CHANGED.notified().await;
					continue;
				}
				let _ = watch_bus().await;
				update_bus(|_| Some(false));
				if watches_bus() {
					tokio::time::sleep(Duration::from_secs(2)).await;
				}
			}
		});
	}
}
