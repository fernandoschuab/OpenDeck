<script lang="ts">
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Profile } from "$lib/Profile";

	import ArrowBendUpLeft from "phosphor-svelte/lib/ArrowBendUpLeft";
	import Folder from "phosphor-svelte/lib/Folder";

	import { t } from "$lib/i18n";
	import { invoke } from "@tauri-apps/api/core";
	import { ask } from "@tauri-apps/plugin-dialog";

	export let device: DeviceInfo;
	export let profile: Profile;
	export let selectedFolder: number | undefined;

	let selectedId: number | undefined;
	let folderName = "";
	let pending = false;
	let error = "";
	let expanded = false;

	$: entries = Object.entries(profile.folders).sort((a, b) => a[1].name.localeCompare(b[1].name));
	$: managedFolder = selectedId === undefined ? undefined : profile.folders[selectedId];

	async function run(action: () => Promise<void>) {
		if (pending) return;
		pending = true;
		error = "";
		try {
			await action();
		} catch (cause) {
			console.error("Folder operation failed", cause);
			error = $t("folders.error");
		} finally {
			pending = false;
		}
	}

	async function save() {
		const profileId = profile.id;
		const name = folderName.trim();
		if (!name) return;
		const folder = selectedId;
		await run(async () => {
			if (folder === undefined) {
				const created = await invoke<{ id: number; profile: Profile }>("create_folder", { device: device.id, profileId, name });
				profile = created.profile;
				selectedId = created.id;
			} else {
				profile = await invoke<Profile>("rename_folder", { device: device.id, profileId, folder, name });
			}
		});
	}

	async function remove() {
		const profileId = profile.id;
		const folder = selectedId;
		if (folder === undefined || !managedFolder) return;
		const name = managedFolder.name;
		await run(async () => {
			if (!(await ask($t("folders.delete_confirm", { name }), { title: $t("folders.delete"), kind: "warning" }))) return;
			profile = await invoke<Profile>("delete_folder", { device: device.id, profileId, folder });
			selectedId = undefined;
			folderName = "";
		});
	}
</script>

<div class="mx-auto flex w-full max-w-2xl flex-col gap-2 px-4 pb-2 text-sm text-neutral-200">
	<div class="flex min-w-0 flex-wrap items-center justify-center gap-x-3 gap-y-1">
		{#if selectedFolder !== undefined}
			<button
				type="button"
				class="flex items-center gap-1.5 rounded-md px-2 py-1 text-neutral-200 hover:bg-neutral-700 cursor-pointer"
				disabled={pending}
				on:click={() => run(async () => await invoke("exit_folder", { device: device.id, profileId: profile.id, folder: selectedFolder }))}
			>
				<ArrowBendUpLeft size={16} />
				{$t("folders.back")}
			</button>
			<span class="min-w-0 truncate font-medium" title={profile.folders[selectedFolder]?.name}>
				{profile.folders[selectedFolder]?.name}
			</span>
		{/if}
		<button
			type="button"
			aria-expanded={expanded}
			class="flex items-center gap-1.5 rounded-md border border-neutral-700 bg-neutral-800 px-2.5 py-1 hover:bg-neutral-700 cursor-pointer"
			on:click={() => (expanded = !expanded)}
		>
			<Folder size={16} />
			{$t("folders.manage")}
		</button>
	</div>
	{#if expanded}
		<div class="flex flex-col items-center gap-2 rounded-lg border border-neutral-700 bg-neutral-800 p-3">
			<label class="flex max-w-full items-center gap-2 text-neutral-300">
				{$t("folders.folder")}
				<select
					value={selectedId ?? ""}
					disabled={pending}
					class="min-w-0 rounded-md border border-neutral-600 bg-neutral-900 px-2 py-1"
					on:change={(event) => {
						selectedId = event.currentTarget.value === "" ? undefined : Number(event.currentTarget.value);
						folderName = selectedId === undefined ? "" : (profile.folders[selectedId]?.name ?? "");
					}}
				>
					<option value="">{$t("folders.new")}</option>
					{#each entries as [id, folder] (id)}
						<option value={Number(id)}>{folder.name}</option>
					{/each}
				</select>
			</label>
			<form class="flex w-full flex-wrap items-center justify-center gap-2" on:submit|preventDefault={save}>
				<input
					bind:value={folderName}
					aria-label={$t("folders.name")}
					placeholder={$t("folders.name")}
					maxlength={80}
					required
					disabled={pending}
					class="min-w-0 max-w-full rounded-md border border-neutral-600 bg-neutral-900 px-2 py-1 placeholder:text-neutral-400"
				/>
				<button
					type="submit"
					disabled={pending || !folderName.trim() || folderName.trim() === managedFolder?.name}
					class="rounded-md bg-neutral-700 px-2.5 py-1 hover:bg-neutral-600 cursor-pointer disabled:opacity-50 disabled:cursor-default"
				>
					{$t(selectedId === undefined ? "folders.create" : "folders.rename")}
				</button>
				{#if selectedId !== undefined}
					<button
						type="button"
						disabled={pending || !managedFolder || selectedFolder !== undefined}
						class="rounded-md border border-neutral-600 px-2.5 py-1 hover:bg-neutral-700 cursor-pointer disabled:opacity-50 disabled:cursor-default"
						on:click={() =>
							run(async () => {
								const folder = selectedId;
								await invoke("open_folder", { device: device.id, profileId: profile.id, folder });
								expanded = false;
							})}
					>
						{$t("folders.open")}
					</button>
					<button
						type="button"
						disabled={pending || !managedFolder}
						class="rounded-md px-2.5 py-1 text-red-300 hover:bg-neutral-700 cursor-pointer disabled:opacity-50"
						on:click={remove}
					>
						{$t("folders.delete")}
					</button>
				{/if}
			</form>
		</div>
	{/if}
	{#if error}
		<p role="alert" class="text-center text-red-300">{error}</p>
	{/if}
</div>
