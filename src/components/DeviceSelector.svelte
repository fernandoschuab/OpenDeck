<script lang="ts">
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { PageSelection, Profile } from "$lib/Profile";

	import { t } from "$lib/i18n";
	import { inspectedInstance, inspectedParentAction, openContextMenu } from "$lib/propertyInspector";
	import { profileManager } from "$lib/singletons";

	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";

	export let devices: { [id: string]: DeviceInfo } = {};
	export let value: string;
	export let selectedProfiles: { [id: string]: Profile } = {};
	export let selectedPages: { [id: string]: number } = {};
	export let selectedFolders: { [id: string]: number | undefined } = {};

	let registered: string[] = [];
	$: {
		if (!value || !devices[value]) value = Object.keys(devices).sort()[0];
		for (const [id, device] of Object.entries(devices)) {
			if (!registered.includes(id)) {
				(async () => {
					let profile: Profile = await invoke("get_selected_profile", { device: device.id });
					selectedProfiles[id] = profile;
					await invoke("set_selected_profile", { device: id, id: profile.id });
					applySelection(await invoke<PageSelection>("get_selected_location", { device: id }));
				})();
				registered.push(id);
			}
		}
	}

	export function reloadProfiles() {
		registered = [];
	}

	listen("switch_profile", async ({ payload }: { payload: { device: string; profile: string } }) => {
		if (payload.device == value) {
			$profileManager?.setProfile(payload.profile);
		} else {
			await invoke("set_selected_profile", { device: payload.device, id: payload.profile });
			selectedProfiles[payload.device] = await invoke("get_selected_profile", { device: payload.device });
			applySelection(await invoke<PageSelection>("get_selected_location", { device: payload.device }));
		}
	});

	listen<PageSelection>("profile_selected", async ({ payload }) => {
		const { device } = payload;
		try {
			const selected = await invoke<Profile>("get_selected_profile", { device });
			const location = await invoke<PageSelection>("get_selected_location", { device });
			if (selected.id !== location.profile || location.profile !== payload.profile) return;
			if (device === value) {
				$profileManager?.syncProfile(selected.id);
				if (selectedProfiles[device]?.id !== selected.id) {
					$inspectedInstance = null;
					$inspectedParentAction = null;
					$openContextMenu = null;
				}
			}
			selectedProfiles[device] = selected;
			applySelection(location);
		} catch (error) {
			console.error("Failed to refresh the selected profile", error);
		}
	});

	function applySelection(payload: PageSelection) {
		const profile = selectedProfiles[payload.device];
		if (profile?.id !== payload.profile) return;
		const folder = payload.folder ?? undefined;
		if (payload.contents) {
			const pages = folder === undefined ? profile.pages : profile.folders[folder]?.pages;
			if (pages) {
				pages[payload.page] = payload.contents;
				selectedProfiles[payload.device] = profile;
			}
		}
		if (payload.device === value && (selectedPages[payload.device] !== payload.page || selectedFolders[payload.device] !== folder)) {
			$inspectedInstance = null;
			$inspectedParentAction = null;
			$openContextMenu = null;
		}
		selectedPages[payload.device] = payload.page;
		selectedFolders[payload.device] = folder;
	}

	listen<PageSelection>("page_changed", ({ payload }) => applySelection(payload));

	let gotEvent = false;
	listen("devices", ({ payload }: { payload: { [id: string]: DeviceInfo } }) => {
		gotEvent = true;
		registered = registered.filter((id) => payload[id]);
		devices = payload;
	}).then(async () => {
		const current: { [id: string]: DeviceInfo } = await invoke("get_devices");
		if (!gotEvent) devices = current;
	});

	let buildInfo: string;
	(async () => (buildInfo = await invoke("get_build_info")))();
	const window = getCurrentWindow();

	$: {
		if (devices[value]) {
			const effectiveCols = Math.min(Math.max(devices[value].columns, devices[value].encoders, devices[value].touchpoints), 8);
			const effectiveRows = Math.min(devices[value].rows + Math.min(devices[value].encoders, 1) + Math.min(devices[value].touchpoints, 1), 4);
			const idealWidth = effectiveCols * 132 + 416;
			const idealHeight = effectiveRows * 132 + 432 + (buildInfo?.split("</summary>")[0]?.includes("darwin") ? 28 : 0);
			(async () => {
				const width = Math.min(idealWidth, screen.availWidth);
				const height = Math.min(idealHeight, screen.availHeight);
				await window.setMinSize(new LogicalSize(width, height));
				await window.setSize(new LogicalSize(width, height));
			})();
		}
	}

	let measure: HTMLSpanElement;
	let selectWidth = 0;
	$: if (value && measure && devices[value]) {
		measure.textContent = devices[value].name;
		selectWidth = measure.offsetWidth + 20;
	}
</script>

{#if Object.keys(devices).length > 0}
	<div class="select-device-wrapper">
		<span bind:this={measure} class="invisible fixed whitespace-pre pointer-events-none text-xl font-semibold" aria-hidden="true"></span>
		<select bind:value style:width="{selectWidth}px" aria-label={$t("device_selector.device")}>
			<option value="" disabled selected>{$t("device_selector.choose_device")}</option>

			{#each Object.entries(devices).sort() as [id, device]}
				<option value={id}>{device.name}</option>
			{/each}
		</select>
	</div>
{/if}
