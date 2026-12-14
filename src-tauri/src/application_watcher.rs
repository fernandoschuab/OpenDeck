use crate::store::{NotProfile, Store};

use std::collections::HashMap;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use active_win_pos_rs::get_active_window;
#[cfg(target_os = "linux")]
use sysinfo::UpdateKind;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use tauri::Emitter;
use tokio::sync::RwLock;

pub type ApplicationProfiles = HashMap<String, HashMap<String, String>>;
impl NotProfile for ApplicationProfiles {}

pub static APPLICATIONS: RwLock<Vec<String>> = RwLock::const_new(Vec::new());
pub static APPLICATION_PROFILES: LazyLock<RwLock<Store<ApplicationProfiles>>> = LazyLock::new(|| RwLock::new(Store::new("applications", &crate::shared::config_dir(), HashMap::new()).unwrap()));
pub static PROFILE_RULES_VERSION: AtomicU64 = AtomicU64::new(0);

pub static APPLICATION_PROCESSES: LazyLock<RwLock<HashMap<String, Vec<u32>>>> = LazyLock::new(|| RwLock::new(HashMap::new()));
pub static APPLICATION_PLUGINS: LazyLock<RwLock<HashMap<String, Vec<String>>>> = LazyLock::new(|| RwLock::new(HashMap::new()));

pub fn gnome_wayland() -> bool {
	cfg!(target_os = "linux")
		&& std::env::var("XDG_SESSION_TYPE").is_ok_and(|kind| kind == "wayland")
		&& std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|desktop| desktop.split(':').any(|desktop| desktop.eq_ignore_ascii_case("GNOME")))
}

async fn focused_app() -> Option<(String, std::path::PathBuf)> {
	#[cfg(target_os = "linux")]
	if gnome_wayland() {
		return tokio::time::timeout(Duration::from_millis(750), crate::app_launcher::focused_window()).await.ok().flatten();
	}
	tokio::task::spawn_blocking(get_active_window)
		.await
		.ok()
		.and_then(Result::ok)
		.map(|win| (win.app_name, win.process_path))
}

pub fn init_application_watcher() {
	tokio::spawn(async move {
		let mut previous = None;
		let app_handle = crate::APP_HANDLE.get().unwrap();
		crate::application_catalog::refresh().await;
		let mut ticks = tokio::time::interval(Duration::from_secs(1));
		ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
		loop {
			ticks.tick().await;
			let Some((name, executable)) = focused_app().await else { continue };
			if name.eq_ignore_ascii_case(crate::shared::PRODUCT_NAME) || executable.file_stem().is_some_and(|name| name == "opendeck") {
				previous = None;
				continue;
			}
			if name.trim().is_empty() {
				continue;
			}
			let focus = (name, executable, PROFILE_RULES_VERSION.load(Ordering::Relaxed), crate::shared::DEVICES.len());
			if previous.as_ref() == Some(&focus) {
				continue;
			}
			let (name, executable, _, _) = &focus;
			let desktop = crate::application_catalog::desktop_key(name, executable);
			if desktop.is_none() {
				let mut applications = APPLICATIONS.write().await;
				if !applications.contains(name) {
					applications.push(name.clone());
					let _ = app_handle.emit("applications", ());
				}
			}
			let changes: Vec<_> = {
				let rules = APPLICATION_PROFILES.read().await;
				crate::shared::DEVICES
					.iter()
					.filter_map(|device| {
						let id = device.key();
						let profile = [desktop.as_deref(), Some(name.as_str()), Some("opendeck_default")]
							.into_iter()
							.flatten()
							.find_map(|key| rules.value.get(key).and_then(|devices| devices.get(id)))?;
						Some((id.clone(), profile.clone()))
					})
					.collect()
			};
			for (device, profile) in changes {
				let current = crate::store::profiles::DEVICE_STORES.write().await.get_selected_profile(&device).ok();
				if current.as_ref() != Some(&profile) {
					let _ = crate::events::frontend::profiles::switch_existing_profile(&device, &profile).await;
				}
			}
			previous = Some(focus);
		}
	});

	tokio::spawn(async move {
		let mut system = System::new();

		loop {
			let watch_plugins = !APPLICATION_PLUGINS.read().await.is_empty();
			let refresh = ProcessRefreshKind::nothing().without_tasks();
			#[cfg(target_os = "linux")]
			let (watch_indicators, refresh) = if crate::app_presence::watches_processes() {
				(true, refresh.with_exe(UpdateKind::OnlyIfNotSet).with_environ(UpdateKind::OnlyIfNotSet))
			} else {
				(false, refresh)
			};
			#[cfg(not(target_os = "linux"))]
			let watch_indicators = false;
			if watch_plugins || watch_indicators {
				system.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh);
			}
			#[cfg(target_os = "linux")]
			if watch_indicators {
				crate::app_presence::refresh_processes(&system);
			}
			if watch_plugins {
				// Snapshot the plugins so APPLICATION_PLUGINS is never awaited while APPLICATION_PROCESSES is held.
				// start_monitoring takes them in the opposite order, so doing so here could deadlock.
				let application_plugins = APPLICATION_PLUGINS.read().await.clone();
				for (application, processes) in APPLICATION_PROCESSES.write().await.iter_mut() {
					let mut alive_processes = Vec::with_capacity(processes.len());
					for pid in processes.iter() {
						if system.process(Pid::from_u32(*pid)).is_some() {
							alive_processes.push(*pid);
						} else {
							for plugin in application_plugins.get(application).into_iter().flatten() {
								let _ = crate::events::outbound::applications::application_did_terminate(plugin, application.clone()).await;
							}
						}
					}
					*processes = alive_processes;
				}
			}

			let application_plugins = APPLICATION_PLUGINS.read().await;
			for (application, plugins) in application_plugins.iter() {
				for process in system.processes_by_exact_name(application.as_ref()) {
					let pid = process.pid().as_u32();
					let mut application_processes = APPLICATION_PROCESSES.write().await;
					let pids = application_processes.entry(application.clone()).or_default();
					if !pids.contains(&pid) {
						pids.push(pid);
						for plugin in plugins {
							let _ = crate::events::outbound::applications::application_did_launch(plugin, application.clone()).await;
						}
					}
				}
			}
			drop(application_plugins);

			tokio::time::sleep(std::time::Duration::from_millis(500)).await;
		}
	});
}

pub async fn start_monitoring(plugin: &str, applications: &Vec<String>) {
	let mut application_plugins = APPLICATION_PLUGINS.write().await;

	for application in applications {
		application_plugins.entry(application.to_owned()).or_default().push(plugin.to_owned());

		let application_processes = APPLICATION_PROCESSES.read().await;
		if let Some(pids) = application_processes.get(application) {
			for _ in pids {
				let _ = crate::events::outbound::applications::application_did_launch(plugin, application.to_owned()).await;
			}
		}
	}
}

pub async fn stop_monitoring(plugin: &str) {
	let mut application_plugins = APPLICATION_PLUGINS.write().await;
	for plugins in application_plugins.values_mut() {
		plugins.retain(|p| p != plugin);
	}
	application_plugins.retain(|_, p| !p.is_empty());
}
