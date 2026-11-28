<script lang="ts">
	import type { ActionInstance } from "$lib/ActionInstance";
	import { parseActionContext } from "$lib/Context";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import { t } from "$lib/i18n";
	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import CaretDown from "phosphor-svelte/lib/CaretDown";
	import { onMount } from "svelte";

	export let instance: ActionInstance;
	export let onSettings: (settings: Record<string, unknown>) => void;

	let devices: Record<string, DeviceInfo> = {};
	let profiles: string[] = [];
	let profileRequest = 0;
	let loading = false;
	let saving = false;
	let error = "";
	let mounted = false;

	$: context = parseActionContext(instance.context);
	$: encoder = context.controller === "Encoder";
	$: device = (typeof instance.settings?.device === "string" && instance.settings.device !== context.device ? instance.settings.device : "") as string;
	$: target = device || context.device;
	$: selectedProfile = typeof instance.settings?.profile === "string" ? instance.settings.profile : "Default";
	$: otherDevices = Object.values(devices)
		.filter((entry) => entry.id !== context.device)
		.sort((a, b) => a.name.localeCompare(b.name) || a.id.localeCompare(b.id));
	$: groups = profileGroups(profiles);
	$: if (mounted) void loadProfiles(target, encoder, devices);

	onMount(() => {
		mounted = true;
		let disconnected = false;
		let version = 0;
		const subscription = listen<Record<string, DeviceInfo>>("devices", ({ payload }) => {
			if (disconnected) return;
			version++;
			devices = payload;
		});
		void invoke<Record<string, DeviceInfo>>("get_devices")
			.then((result) => {
				if (!disconnected && version === 0) devices = result;
			})
			.catch(reportError);
		return () => {
			disconnected = true;
			profileRequest++;
			void subscription.then((unlisten) => unlisten());
		};
	});

	function reportError(cause: unknown) {
		console.error("Switch Profile settings failed", cause);
		error = $t("switch_profile.error");
	}

	async function listProfiles(deviceId: string) {
		const values = await invoke<string[]>("get_profiles", { device: deviceId });
		return [...new Set(values)].sort((a, b) => a.localeCompare(b));
	}

	async function loadProfiles(deviceId: string, isEncoder: boolean, connected: Record<string, DeviceInfo>) {
		const request = ++profileRequest;
		profiles = [];
		if (isEncoder || (deviceId !== context.device && !connected[deviceId])) {
			loading = false;
			return;
		}
		loading = true;
		try {
			const available = await listProfiles(deviceId);
			if (request === profileRequest) profiles = available;
		} catch (cause) {
			if (request === profileRequest) reportError(cause);
		} finally {
			if (request === profileRequest) loading = false;
		}
	}

	function profileGroups(values: string[]) {
		const result = new Map<string, { id: string; name: string }[]>();
		for (const id of values) {
			const split = id.indexOf("/");
			const group = split === -1 ? "" : id.slice(0, split);
			const item = { id, name: id.slice(split + 1) };
			const entries = result.get(group) ?? [];
			entries.push(item);
			result.set(group, entries);
		}
		return result;
	}

	async function save(newDevice: string, newProfile: string) {
		if (saving) return;
		error = "";
		saving = true;
		try {
			const settings = { ...instance.settings, device: newDevice || null };
			if (!encoder) {
				if (newDevice !== device) {
					const available = await listProfiles(newDevice || context.device);
					if (!available.length) return;
					newProfile = available.includes(newProfile) ? newProfile : available.includes("Default") ? "Default" : available[0];
				} else if (!profiles.includes(newProfile)) {
					return;
				}
				settings.profile = newProfile;
			}
			await invoke("set_instance_settings", { context: instance.context, settings });
			onSettings(settings);
		} catch (cause) {
			reportError(cause);
		} finally {
			saving = false;
		}
	}

	function changeDevice(event: Event & { currentTarget: HTMLSelectElement }) {
		const next = event.currentTarget.value;
		event.currentTarget.value = device;
		void save(next, selectedProfile);
	}

	function changeProfile(event: Event & { currentTarget: HTMLSelectElement }) {
		const next = event.currentTarget.value;
		event.currentTarget.value = selectedProfile;
		void save(device, next);
	}
</script>

<div class="flex flex-col gap-3 p-4 text-sm text-neutral-200">
	<div class="flex flex-wrap items-start gap-3">
		<label class="flex min-w-0 max-w-full flex-col gap-1">
			{$t("switch_profile.device")}
			<span class="relative w-56 max-w-full">
				<select class="profile-select w-full rounded-md border border-neutral-600 py-1.5 pl-2.5 pr-8" value={device} disabled={saving} on:change={changeDevice}>
					<option value="">{$t("switch_profile.this_device")}</option>
					{#if device && !devices[device]}
						<option value={device} disabled>{$t("switch_profile.unavailable", { name: device })}</option>
					{/if}
					{#each otherDevices as entry (entry.id)}
						<option value={entry.id}>{entry.name} · {entry.id}</option>
					{/each}
				</select>
				<span class="pointer-events-none absolute inset-y-0 right-2.5 flex items-center text-neutral-400" aria-hidden="true">
					<CaretDown size={14} />
				</span>
			</span>
		</label>
		{#if !encoder}
			<label class="flex min-w-0 max-w-full flex-col gap-1">
				{$t("switch_profile.profile")}
				<span class="relative w-56 max-w-full">
					<select
						class="profile-select w-full rounded-md border border-neutral-600 py-1.5 pl-2.5 pr-8"
						value={selectedProfile}
						disabled={saving || loading || !profiles.length}
						on:change={changeProfile}
					>
						{#if !profiles.includes(selectedProfile)}
							<option value={selectedProfile} disabled>
								{loading ? $t("switch_profile.loading") : $t("switch_profile.unavailable", { name: selectedProfile })}
							</option>
						{/if}
						{#each groups.get("") ?? [] as item (item.id)}
							<option value={item.id}>{item.name}</option>
						{/each}
						{#each Array.from(groups).filter(([group]) => group) as [group, items] (group)}
							<optgroup label={group}>
								{#each items as item (item.id)}
									<option value={item.id}>{item.id}</option>
								{/each}
							</optgroup>
						{/each}
					</select>
					<span class="pointer-events-none absolute inset-y-0 right-2.5 flex items-center text-neutral-400" aria-hidden="true">
						<CaretDown size={14} />
					</span>
				</span>
			</label>
		{/if}
	</div>
	{#if encoder}
		<p class="text-neutral-300">{$t("switch_profile.wheel_hint")}</p>
	{/if}
	{#if error}
		<p role="alert" class="text-red-300">{error}</p>
	{/if}
</div>

<style>
	.profile-select {
		-webkit-appearance: none;
		appearance: none;
		color-scheme: dark;
		cursor: pointer;
	}

	.profile-select,
	.profile-select option,
	.profile-select optgroup {
		background-color: var(--color-neutral-900, #171717);
		color: var(--color-neutral-200, #e5e5e5);
	}

	.profile-select:disabled,
	.profile-select option:disabled {
		color: var(--color-neutral-400, #a3a3a3);
		cursor: not-allowed;
		opacity: 1;
	}

	.profile-select:focus-visible {
		outline: 2px solid var(--color-blue-500, #3b82f6);
		outline-offset: 2px;
	}
</style>
