<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import { onMount, tick } from "svelte";
	import { t } from "$lib/i18n";

	type Icon = { id: string; name: string; svg: string };
	type Collection = { id: string; name: string; icons: Icon[] };
	type Library = { collections: Collection[] };
	type EditForm = "create" | "rename_collection" | "rename_icon";

	export let onPreview: (source: string | null) => void;
	export let onApply: (source: string) => Promise<void>;
	export let onClose: () => void;

	let collections: Collection[] = [];
	let collectionId = "";
	let iconId = "";
	let query = "";
	let busy = true;
	let error = "";
	let form: EditForm | null = null;
	let confirmRemove: "collection" | "icon" | null = null;
	let name = "";
	let nameInput: HTMLInputElement;
	let collectionSelect: HTMLSelectElement;
	let newCollection: HTMLButtonElement;
	let fileInput: HTMLInputElement;

	const previews = new Map<string, { svg: string; source: string }>();
	$: collection = collections.find((item) => item.id === collectionId);
	$: selected = collection?.icons.find((icon) => icon.id === iconId);
	$: visibleIcons = collection?.icons.filter((icon) => icon.name.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())) ?? [];
	$: onPreview(selected ? sourceFor(selected) : null);

	function sourceFor(icon: Icon) {
		const cached = previews.get(icon.id);
		if (cached?.svg === icon.svg) return cached.source;
		const source = "data:image/svg+xml," + encodeURIComponent(icon.svg.replace(/^\uFEFF/, ""));
		previews.set(icon.id, { svg: icon.svg, source });
		return source;
	}

	function setLibrary(library: Library) {
		collections = library.collections;
		if (!collections.some((item) => item.id === collectionId)) collectionId = collections[0]?.id ?? "";
		const ids = new Set(collections.flatMap((item) => item.icons.map((icon) => icon.id)));
		for (const key of previews.keys()) {
			if (!ids.has(key)) previews.delete(key);
		}
	}

	function describeError(reason: unknown) {
		const detail = String(reason);
		for (const key of ["invalid_svg", "unsupported_svg", "too_large"] as const) {
			if (detail.startsWith(key + ": ")) return $t("icon_library." + key, { name: detail.slice(key.length + 2) });
		}
		if (["invalid_name", "duplicate_collection", "library_limit", "import_limit"].includes(detail)) return $t("icon_library." + detail);
		return $t("icon_library.error");
	}

	onMount(() => {
		void loadLibrary();
	});

	async function loadLibrary() {
		busy = true;
		error = "";
		try {
			setLibrary(await invoke<Library>("get_icon_library"));
		} catch (reason) {
			error = describeError(reason);
		} finally {
			busy = false;
		}
		await tick();
		(collectionSelect ?? newCollection)?.focus();
	}

	async function edit(kind: string, fields: Record<string, unknown> = {}) {
		if (busy) return false;
		busy = true;
		error = "";
		try {
			const library = await invoke<Library>("edit_icon_library", { edit: { kind, ...fields } });
			setLibrary(library);
			if (kind === "create_collection") chooseCollection(library.collections.at(-1)?.id ?? "");
			return true;
		} catch (reason) {
			error = describeError(reason);
			return false;
		} finally {
			busy = false;
		}
	}

	function chooseCollection(id: string) {
		collectionId = id;
		iconId = "";
		query = "";
		form = null;
		confirmRemove = null;
	}

	async function showForm(next: EditForm) {
		confirmRemove = null;
		form = next;
		name = next === "rename_collection" ? (collection?.name ?? "") : next === "rename_icon" ? (selected?.name ?? "") : "";
		await tick();
		nameInput?.focus();
		nameInput?.select();
	}

	async function submitName() {
		if (!form || !name.trim()) return;
		const kind = form === "create" ? "create_collection" : form;
		if (await edit(kind, { collectionId, iconId, name })) {
			form = null;
			await tick();
			collectionSelect?.focus();
		}
	}

	async function remove() {
		const kind = confirmRemove;
		if (!kind) return;
		if (await edit(kind === "collection" ? "remove_collection" : "remove_icon", { collectionId, iconId })) {
			iconId = "";
			confirmRemove = null;
			await tick();
			(collectionSelect ?? newCollection)?.focus();
		}
	}

	async function importFiles(files: FileList | null) {
		const batch = Array.from(files ?? []);
		if (!batch.length || busy || !collection) return;
		if (batch.length > 64) {
			error = $t("icon_library.import_limit");
			return;
		}
		const invalid = batch.find((file) => !/\.svg$/i.test(file.name) || file.size > 128 * 1024);
		if (invalid) {
			error = $t("icon_library." + (invalid.size > 128 * 1024 ? "too_large" : "invalid_svg"), { name: invalid.name });
			return;
		}

		busy = true;
		error = "";
		const id = collection.id;
		try {
			const icons = await Promise.all(batch.map(async (file) => ({ name: file.name.replace(/\.svg$/i, ""), svg: await file.text() })));
			setLibrary(await invoke<Library>("edit_icon_library", { edit: { kind: "import_icons", collectionId: id, icons } }));
			query = "";
		} catch (reason) {
			error = describeError(reason);
		} finally {
			busy = false;
		}
	}

	async function apply() {
		if (busy || !selected) return;
		busy = true;
		error = "";
		try {
			await onApply(sourceFor(selected));
		} catch (reason) {
			console.error(reason);
			error = $t("icon_library.apply_error");
		} finally {
			busy = false;
		}
	}
</script>

<section class="mx-1 mt-3 border-t border-neutral-500 px-2 pt-3 pb-2 text-sm text-neutral-200" aria-label={$t("icon_library.title")} aria-busy={busy}>
	<fieldset disabled={busy} class="library min-w-0">
		<div class="flex flex-wrap items-center gap-2">
			{#if collections.length}
				<div class="select-wrapper min-w-28 max-w-full flex-1">
					<select
						bind:this={collectionSelect}
						value={collectionId}
						class="w-full bg-neutral-800! pr-9!"
						aria-label={$t("icon_library.collection")}
						on:change={(event) => chooseCollection(event.currentTarget.value)}
					>
						{#each collections as item (item.id)}
							<option value={item.id}>{item.name}</option>
						{/each}
					</select>
				</div>
			{/if}
			<button bind:this={newCollection} class="library-button" type="button" on:click={() => showForm("create")}>{$t("icon_library.create")}</button>
			{#if collection}
				<button class="library-button" type="button" on:click={() => fileInput.click()}>{$t("icon_library.import")}</button>
				<input
					bind:this={fileInput}
					type="file"
					accept=".svg,image/svg+xml"
					class="hidden"
					multiple
					on:change={(event) => {
						void importFiles(event.currentTarget.files);
						event.currentTarget.value = "";
					}}
				/>
			{/if}
		</div>

		{#if collection}
			<div class="mt-2 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs">
				<button type="button" class="hover:underline" on:click={() => showForm("rename_collection")}>{$t("icon_library.rename_collection")}</button>
				<button
					type="button"
					class="text-red-300 hover:underline"
					on:click={() => {
						form = null;
						confirmRemove = "collection";
					}}
				>
					{$t("icon_library.remove_collection")}
				</button>
			</div>
		{/if}
		{#if form}
			<form class="mt-3 flex flex-wrap items-end gap-2" on:submit|preventDefault={submitName}>
				<label class="flex min-w-32 flex-1 flex-col gap-1">
					<span>{$t(form === "rename_icon" ? "icon_library.icon_name" : "icon_library.collection_name")}</span>
					<input class="library-input" bind:this={nameInput} bind:value={name} required maxlength="100" />
				</label>
				<button class="library-button" type="submit" disabled={!name.trim()}>{$t("icon_library.save")}</button>
				<button class="library-button" type="button" on:click={() => (form = null)}>{$t("colour_picker.cancel")}</button>
			</form>
		{:else if confirmRemove}
			<div class="mt-3 rounded-md border border-neutral-500 bg-neutral-800 p-2">
				<p>{$t("icon_library.confirm_" + confirmRemove, { name: confirmRemove === "collection" ? (collection?.name ?? "") : (selected?.name ?? "") })}</p>
				<div class="mt-2 flex justify-end gap-2">
					<button class="library-button" type="button" on:click={() => (confirmRemove = null)}>{$t("colour_picker.cancel")}</button>
					<button class="library-button text-red-300" type="button" on:click={remove}>{$t("icon_library.remove")}</button>
				</div>
			</div>
		{/if}

		{#if collection?.icons.length}
			<input
				class="library-input mt-3 w-full"
				type="search"
				bind:value={query}
				aria-label={$t("icon_library.search")}
				placeholder={$t("icon_library.search")}
			/>
			{#if visibleIcons.length}
				<div class="mt-2 grid max-h-40 grid-cols-[repeat(auto-fill,minmax(4.75rem,1fr))] gap-1.5 overflow-y-auto p-0.5">
					{#each visibleIcons as icon (icon.id)}
						<button
							class="grid min-w-0 justify-items-center gap-1 rounded-md border border-neutral-500 p-1.5 text-xs hover:bg-neutral-600"
							class:border-blue-400={icon.id === iconId}
							class:bg-neutral-800={icon.id === iconId}
							aria-pressed={icon.id === iconId}
							title={icon.name}
							type="button"
							on:click={() => {
								iconId = icon.id;
								form = null;
								confirmRemove = null;
							}}
						>
							<span class="icon-tile grid size-9 place-items-center rounded">
								<img class="size-7 object-contain" src={sourceFor(icon)} alt="" loading="lazy" decoding="async" draggable="false" />
							</span>
							<span class="w-full truncate">{icon.name}</span>
						</button>
					{/each}
				</div>
			{:else}
				<p class="mt-3 text-neutral-300">{$t("icon_library.no_results")}</p>
			{/if}
		{:else if !busy && !error}
			<p class="mt-3 text-neutral-300">{$t(collection ? "icon_library.empty_collection" : "icon_library.empty_library")}</p>
		{/if}

		{#if selected}
			<div class="mt-2 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs">
				<p class="max-w-40 truncate font-medium" title={selected.name}>{selected.name}</p>
				<button type="button" class="hover:underline" on:click={() => showForm("rename_icon")}>{$t("icon_library.rename_icon")}</button>
				<button
					type="button"
					class="text-red-300 hover:underline"
					on:click={() => {
						form = null;
						confirmRemove = "icon";
					}}>{$t("icon_library.remove_icon")}</button
				>
			</div>
		{/if}
		{#if error}<p class="mt-2 text-red-300 wrap-anywhere" role="alert">{error}</p>{/if}
		<div class="mt-3 flex justify-end gap-2">
			<button class="library-button" type="button" on:click={onClose}>{$t("settings.close")}</button>
			<button
				class="rounded-md bg-blue-600 px-3 py-1 font-medium text-white hover:bg-blue-500 disabled:opacity-50"
				type="button"
				disabled={!selected}
				on:click={apply}>{$t("icon_library.apply")}</button
			>
		</div>
	</fieldset>
</section>

<style>
	.library-button {
		border: 1px solid var(--color-neutral-500, #737373);
		border-radius: 0.375rem;
		padding: 0.25rem 0.5rem;
	}

	.library-input {
		min-width: 0;
		border: 1px solid var(--color-neutral-500, #737373);
		border-radius: 0.375rem;
		background: var(--color-neutral-800, #262626);
		color: var(--color-neutral-100, #f5f5f5);
		padding: 0.25rem 0.5rem;
	}

	.library-button:enabled:hover {
		background: var(--color-neutral-600, #525252);
	}

	.library-button:disabled {
		opacity: 0.5;
	}

	.library-input::placeholder {
		color: var(--color-neutral-400, #a3a3a3);
	}

	.library :is(button, input, select):focus-visible {
		outline: 2px solid #93c5fd;
		outline-offset: 2px;
	}

	.icon-tile {
		background: repeating-conic-gradient(#737373 0% 25%, #525252 0% 50%) 0 0 / 8px 8px;
	}
</style>
