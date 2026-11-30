import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { derived, readable } from "svelte/store";

const runningKeys = readable<ReadonlySet<string>>(new Set(), (set) => {
	let active = true;
	let received = false;
	const update = (keys: string[]) => {
		if (active) set(new Set(keys));
	};
	const subscription = listen<string[]>("running_app_keys", ({ payload }) => {
		received = true;
		update(payload);
	});
	void subscription
		.then(() => invoke<string[]>("get_running_app_keys"))
		.then((keys) => {
			if (!received) update(keys);
		})
		.catch((error) => console.error("Failed to load running apps", error));
	return () => {
		active = false;
		void subscription.then(
			(unlisten) => unlisten(),
			() => {},
		);
	};
});

const inactive = readable(false);

export function appIsRunning(context: string | undefined) {
	return context ? derived(runningKeys, (keys) => keys.has(context)) : inactive;
}
