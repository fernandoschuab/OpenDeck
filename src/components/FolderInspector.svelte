<script lang="ts">
	import type { ActionInstance } from "$lib/ActionInstance";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import { folderIdOf, unlinkedFolders, type Profile } from "$lib/Profile";
	import { t } from "$lib/i18n";
	import { invoke } from "@tauri-apps/api/core";

	export let device: DeviceInfo;
	export let profile: Profile;
	export let instance: ActionInstance;

	let name = "";
	let busy = false;
	let error = "";

	$: folderId = folderIdOf(instance);
	$: folder = folderId === undefined ? undefined : profile.folders[folderId];
	$: savedName = folder?.name ?? "";
	$: name = savedName;
	$: legacyFolders = folder ? [] : unlinkedFolders(profile);

	async function run(action: () => Promise<void>) {
		if (busy) return;
		busy = true;
		error = "";
		try {
			await action();
		} catch (cause) {
			console.error("Folder inspector operation failed", cause);
			error = $t("folders.error");
		} finally {
			busy = false;
		}
	}

	async function rename() {
		const folder = folderId;
		const profileId = profile.id;
		const value = name.trim();
		if (folder === undefined || !value || value === savedName) return;
		await run(async () => {
			const updated = await invoke<Profile>("rename_folder", { device: device.id, profileId, folder, name: value });
			if (profile.id === profileId) profile = updated;
		});
	}

	async function open() {
		if (folderId !== undefined) {
			await run(async () => {
				await invoke("open_folder", { device: device.id, profileId: profile.id, folder: folderId });
			});
		}
	}

	async function linkFolder(value: string) {
		if (!value) return;
		const target = instance;
		await run(async () => {
			const settings = { ...target.settings, folder: Number(value) };
			await invoke("set_instance_settings", { context: target.context, settings });
			target.settings = settings;
			profile = profile;
		});
	}
</script>

<div class="flex flex-col gap-2 p-4 text-sm text-neutral-200">
	{#if folder}
		<form class="flex flex-wrap items-end gap-2" on:submit|preventDefault={rename}>
			<label class="flex min-w-0 flex-col gap-1">
				{$t("folders.name")}
				<input
					bind:value={name}
					class="min-w-0 rounded-md border border-neutral-600 bg-neutral-900 px-2.5 py-1.5"
					maxlength={80}
					required
					disabled={busy}
				/>
			</label>
			<button
				type="submit"
				class="rounded-md border border-neutral-600 px-2.5 py-1.5 hover:bg-neutral-700 disabled:opacity-50"
				disabled={busy || !name.trim() || name.trim() === savedName}
			>
				{$t("folders.rename")}
			</button>
			<button
				type="button"
				class="rounded-md bg-neutral-700 px-2.5 py-1.5 hover:bg-neutral-600 disabled:opacity-50"
				disabled={busy}
				on:click={open}
			>
				{$t("folders.open")}
			</button>
		</form>
	{:else if legacyFolders.length}
		<label class="flex flex-wrap items-center gap-2">
			{$t("folders.target")}
			<select
				value=""
				class="min-w-0 max-w-full rounded-md border border-neutral-600 bg-neutral-900 px-2.5 py-1.5"
				disabled={busy}
				on:change={(event) => linkFolder(event.currentTarget.value)}
			>
				<option value="">{$t("folders.choose")}</option>
				{#each legacyFolders as [id, folder] (id)}
					<option value={id}>{folder.name}</option>
				{/each}
			</select>
		</label>
	{:else}
		<p>{$t("folders.legacy_unlinked")}</p>
	{/if}
	{#if error}
		<p role="alert" class="text-red-300">{error}</p>
	{/if}
</div>
