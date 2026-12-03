<script lang="ts">
	import { invoke } from "@tauri-apps/api/core";
	import { onMount, tick } from "svelte";
	import { defaultIconColour } from "$lib/actionColours";
	import { t } from "$lib/i18n";
	import duotoneCategories from "$lib/phosphorDuotoneCategories.json";
	import ClockCounterClockwise from "phosphor-svelte/lib/ClockCounterClockwise";
	import DotsThree from "phosphor-svelte/lib/DotsThree";
	import FolderSimple from "phosphor-svelte/lib/FolderSimple";
	import ImageSquare from "phosphor-svelte/lib/ImageSquare";
	import MagnifyingGlass from "phosphor-svelte/lib/MagnifyingGlass";
	import Plus from "phosphor-svelte/lib/Plus";
	import UploadSimple from "phosphor-svelte/lib/UploadSimple";
	import X from "phosphor-svelte/lib/X";

	type Icon = { id: string; name: string; svg: string };
	type Collection = { id: string; name: string; icons: Icon[] };
	type Library = { collections: Collection[] };
	type SearchResult = { icon: Icon; collection: Collection; key: string; compact: string; categories: string[] };
	type Rejection = { name: string; reason: string };
	type ImportResult = { collectionId: string | null; imported: number; rejected: { index: number; reason: string }[] };
	type EditForm = "create" | "rename_collection" | "rename_icon";

	export let onPreview: (source: string | null, name?: string) => void;
	export let onPickColour: () => void;
	export let iconColour: string | null;
	export let backgroundColour: string;
	export let imageScale: number;
	export let colourButton: HTMLButtonElement | undefined = undefined;
	export let onApply: (source: string) => Promise<void>;
	export let busy = true;
	export let collectionId = "";

	let collections: Collection[] = [];
	let filter = "all";
	let recentIds: string[] = [];
	let iconId = "";
	let query = "";
	let error = "";
	let form: EditForm | null = null;
	let confirmRemove: "collection" | "icon" | null = null;
	let name = "";
	let nameInput: HTMLInputElement;
	let searchInput: HTMLInputElement;
	let resultsPane: HTMLDivElement;
	let menu: "collection" | "icon" | null = null;
	let directoryInput: HTMLInputElement;
	let dragDepth = 0;
	let importing = false;
	const pageSize = 120;
	let limit = pageSize;
	let imports: { total: number; processed: number; imported: number; rejected: Rejection[] } | null = null;
	let newCollection: HTMLButtonElement;
	let fileInput: HTMLInputElement;

	const previews = new Map<string, { svg: string; source: string }>();
	const recentStorageKey = "opendeck.iconLibrary.recents";
	const recentLimit = 32;
	const categoryIds = [...Object.keys(duotoneCategories), "other"];
	const categoriesByName = new Map<string, string[]>();
	for (const [category, names] of Object.entries(duotoneCategories)) {
		for (const name of names) {
			const categories = categoriesByName.get(name);
			if (categories) categories.push(category);
			else categoriesByName.set(name, [category]);
		}
	}

	$: collection = collections.find((item) => item.id === collectionId);
	$: searchIndex = collections.flatMap((owner) =>
		owner.icons.map((icon): SearchResult => {
			const key = searchKey(icon.name);
			const name = icon.name.toLowerCase();
			const categories = categoriesByName.get(name) ?? (name.endsWith("-duotone") ? ["other"] : []);
			return { icon, collection: owner, key, compact: key.replaceAll(" ", ""), categories };
		}),
	);
	$: collectionIcons = searchIndex.filter((entry) => entry.collection.id === collectionId);
	$: categoryCounts = countCategories(collectionIcons);
	$: entriesById = new Map(searchIndex.map((entry) => [entry.icon.id, entry]));
	$: recentIcons = recentIds.flatMap((id) => entriesById.get(id) ?? []);
	$: terms = searchKey(query).split(" ").filter(Boolean);
	$: searching = terms.length > 0;
	$: searchLabel = $t(filter === "all" ? "icon_library.search" : "icon_library.search_filter");
	$: scope =
		filter === "all"
			? searching
				? searchIndex
				: collectionIcons
			: filter === "recent"
				? recentIcons
				: collectionIcons.filter((entry) => entry.categories.includes(filter));
	$: matches = searching ? scope.filter((entry) => terms.every((term) => matchesTerm(entry, term))) : scope;
	$: visibleIcons = matches.slice(0, limit);
	$: selection = matches.find((entry) => entry.icon.id === iconId);
	$: selected = selection?.icon;
	$: onPreview(selected ? sourceFor(selected) : null, selected?.name);

	function searchKey(value: string) {
		return value
			.normalize("NFKD")
			.replace(/\p{M}/gu, "")
			.toLowerCase()
			.replace(/[^\p{L}\p{N}]+/gu, " ")
			.trim();
	}

	function matchesTerm(entry: SearchResult, term: string) {
		return entry.key.includes(term) || (term.length > 1 && entry.compact.includes(term));
	}

	function countCategories(entries: SearchResult[]) {
		const counts = new Map<string, number>();
		for (const entry of entries) {
			for (const category of entry.categories) counts.set(category, (counts.get(category) ?? 0) + 1);
		}
		return counts;
	}

	function readRecentIds(): string[] {
		try {
			const value: unknown = JSON.parse(localStorage.getItem(recentStorageKey) ?? "[]");
			if (Array.isArray(value)) {
				return [...new Set(value.filter((id): id is string => typeof id === "string"))].slice(0, recentLimit);
			}
		} catch {
			// Keep the picker usable if storage is unavailable.
		}
		return [];
	}

	function recordRecent(id: string) {
		recentIds = [...new Set([id, ...readRecentIds(), ...recentIds])].slice(0, recentLimit);
		try {
			localStorage.setItem(recentStorageKey, JSON.stringify(recentIds));
		} catch {
			// The current picker can still use its in-memory history.
		}
	}

	function chooseFilter(value: string) {
		filter = value;
		search(query);
	}

	function search(value: string) {
		query = value;
		limit = pageSize;
		menu = null;
		form = null;
		confirmRemove = null;
		if (resultsPane) resultsPane.scrollTop = 0;
	}

	function clearSearch() {
		search("");
		searchInput?.focus();
	}

	function searchKeys(event: KeyboardEvent) {
		if (event.isComposing) return;
		if (event.key === "Escape" && query) {
			event.stopPropagation();
			event.preventDefault();
			clearSearch();
		} else if ((event.key === "Enter" || event.key === "ArrowDown") && visibleIcons.length && !busy) {
			event.preventDefault();
			resultsPane?.querySelector<HTMLButtonElement>("button.icon-card")?.focus();
		}
	}

	function showNextPage() {
		limit += pageSize;
	}

	function loadMoreOnScroll(button: HTMLButtonElement) {
		const observer = new IntersectionObserver(
			(entries) => {
				if (entries.some((entry) => entry.isIntersecting) && !busy) showNextPage();
			},
			{ root: button.closest(".results"), rootMargin: "0px 0px 160px 0px" },
		);
		observer.observe(button);
		return { destroy: () => observer.disconnect() };
	}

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
		if (["invalid_name", "duplicate_collection", "library_limit"].includes(detail)) return $t("icon_library." + detail);
		return $t("icon_library.error");
	}

	onMount(() => {
		recentIds = readRecentIds();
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
		filter = "all";
		iconId = "";
		search("");
	}

	async function showForm(next: EditForm) {
		confirmRemove = null;
		menu = null;
		form = next;
		name = next === "rename_collection" ? (collection?.name ?? "") : next === "rename_icon" ? (selected?.name ?? "") : "";
		await tick();
		nameInput?.focus();
		nameInput?.select();
	}

	async function submitName() {
		if (!form || !name.trim()) return;
		const kind = form === "create" ? "create_collection" : form;
		const ownerId = kind === "rename_icon" ? selection?.collection.id : collectionId;
		if (await edit(kind, { collectionId: ownerId, iconId, name })) {
			form = null;
			await tick();
			(searchInput ?? newCollection)?.focus();
		}
	}

	async function remove() {
		const kind = confirmRemove;
		if (!kind) return;
		const ownerId = kind === "icon" ? selection?.collection.id : collectionId;
		if (await edit(kind === "collection" ? "remove_collection" : "remove_icon", { collectionId: ownerId, iconId })) {
			iconId = "";
			confirmRemove = null;
			await tick();
			(searchInput ?? newCollection)?.focus();
		}
	}

	function describeRejected(file: Rejection) {
		if (file.reason === "invalid_svg" || file.reason === "unsupported_svg" || file.reason === "too_large") {
			return $t("icon_library." + file.reason, { name: file.name.replaceAll("$", () => "$$") });
		}
		return file.name + " · " + $t("icon_library." + (file.reason === "invalid_name" ? "invalid_name" : "read_error"));
	}

	async function dropFiles(event: DragEvent) {
		if (!event.dataTransfer?.types.includes("Files")) return;
		event.preventDefault();
		event.stopPropagation();
		dragDepth = 0;
		if (busy) return;
		const entries = Array.from(event.dataTransfer.items)
			.map((item) => item.webkitGetAsEntry?.())
			.filter((entry): entry is FileSystemEntry => !!entry);
		const fallback = Array.from(event.dataTransfer.files);
		if (!entries.some((entry) => entry.isDirectory)) {
			await importFiles(fallback);
			return;
		}
		busy = true;
		importing = true;
		error = "";
		imports = null;
		try {
			const files: File[] = [];
			for (const entry of entries) await collectSvg(entry, files);
			if (files.length) await processImport(files);
			else error = $t("icon_library.no_svg_files");
		} catch (reason) {
			error = describeError(reason);
		} finally {
			importing = false;
			busy = false;
		}
	}

	async function collectSvg(entry: FileSystemEntry, files: File[]) {
		if (entry.isFile && /\.svg$/i.test(entry.name)) {
			files.push(await new Promise<File>((resolve, reject) => (entry as FileSystemFileEntry).file(resolve, reject)));
		} else if (entry.isDirectory) {
			const reader = (entry as FileSystemDirectoryEntry).createReader();
			for (;;) {
				const children = await new Promise<FileSystemEntry[]>((resolve, reject) => reader.readEntries(resolve, reject));
				if (!children.length) break;
				for (const child of children) await collectSvg(child, files);
			}
		}
	}

	async function importFiles(files: File[], folder = false) {
		if (!files.length || busy) return;
		const candidates = folder ? files.filter((file) => /\.svg$/i.test(file.name)) : files;
		if (!candidates.length) {
			imports = null;
			error = $t("icon_library.no_svg_files");
			return;
		}
		busy = true;
		importing = true;
		try {
			await processImport(candidates);
		} finally {
			importing = false;
			busy = false;
		}
	}

	async function processImport(files: File[]) {
		error = "";
		menu = null;
		form = null;
		confirmRemove = null;
		const report = { total: files.length, processed: 0, imported: 0, rejected: [] as Rejection[] };
		imports = { ...report };
		let destination = collectionId || null;
		let batch: { file: File; name: string; svg: string }[] = [];
		let bytes = 0;

		async function flush() {
			if (!batch.length) return;
			const result = await invoke<ImportResult>("import_icon_files", {
				collectionId: destination,
				defaultName: $t("icon_library.default_collection"),
				icons: batch.map(({ name, svg }) => ({ name, svg })),
			});
			destination = result.collectionId;
			report.imported += result.imported;
			report.processed += batch.length;
			for (const item of result.rejected) report.rejected.push({ name: batch[item.index].file.name, reason: item.reason });
			imports = { ...report };
			batch = [];
			bytes = 0;
			await new Promise<void>((resolve) => setTimeout(resolve, 0));
		}

		try {
			for (const file of files) {
				const rejection = !/\.svg$/i.test(file.name) ? "invalid_svg" : file.size > 128 * 1024 ? "too_large" : null;
				if (rejection) {
					report.rejected.push({ name: file.name, reason: rejection });
					report.processed++;
					continue;
				}
				if (bytes + file.size > 512 * 1024 || batch.length >= 256) await flush();
				try {
					batch.push({ file, name: file.name.replace(/\.svg$/i, ""), svg: await file.text() });
					bytes += file.size;
				} catch {
					report.rejected.push({ name: file.name, reason: "read_error" });
					report.processed++;
				}
			}
			await flush();
		} catch (reason) {
			error = describeError(reason);
		} finally {
			imports = { ...report };
			if (report.imported) {
				try {
					setLibrary(await invoke<Library>("get_icon_library"));
					if (destination) chooseCollection(destination);
				} catch (reason) {
					error = describeError(reason);
				}
			}
		}
	}

	function directoryPicker(input: HTMLInputElement) {
		input.setAttribute("webkitdirectory", "");
	}

	function markForRemoval(target: "collection" | "icon") {
		menu = null;
		form = null;
		confirmRemove = target;
	}

	async function apply() {
		if (busy || !selected) return;
		const icon = selected;
		busy = true;
		error = "";
		try {
			await onApply(sourceFor(icon));
			recordRecent(icon.id);
		} catch (reason) {
			console.error(reason);
			error = $t("icon_library.apply_error");
		} finally {
			busy = false;
		}
	}
</script>

<section
	class="library"
	class:transparent-background={backgroundColour === "transparent"}
	style:--key-background={backgroundColour}
	aria-label={$t("icon_library.title")}
	aria-busy={busy}
>
	<div
		class="library-grid"
		role="region"
		aria-label={$t("icon_library.drop_files")}
		on:dragenter={(event) => {
			if (!event.dataTransfer?.types.includes("Files")) return;
			event.preventDefault();
			dragDepth++;
		}}
		on:dragleave={() => (dragDepth = Math.max(0, dragDepth - 1))}
		on:dragover={(event) => {
			if (!event.dataTransfer?.types.includes("Files")) return;
			event.preventDefault();
			event.dataTransfer.dropEffect = busy ? "none" : "copy";
		}}
		on:drop={dropFiles}
	>
		<aside class="collections" aria-label={$t("icon_library.collections")}>
			<div class="aside-title">
				<h2>{$t("icon_library.collections")}</h2>
				<button
					bind:this={newCollection}
					class="icon-button"
					type="button"
					title={$t("icon_library.create")}
					aria-label={$t("icon_library.create")}
					disabled={busy}
					on:click={() => showForm("create")}><Plus size={18} /></button
				>
			</div>
			<div class="collection-list">
				{#each collections as item (item.id)}
					<button
						type="button"
						class="collection-row"
						class:active={collectionId === item.id}
						aria-pressed={collectionId === item.id}
						title={item.name}
						disabled={busy}
						on:click={() => chooseCollection(item.id)}
					>
						<FolderSimple size={16} />
						<span class="truncate">{item.name}</span>
						<span class="count">{item.icons.length}</span>
					</button>
				{/each}
			</div>
		</aside>

		<div class="catalog">
			<header class="catalog-header">
				<div class="flex min-w-0 items-center gap-1.5">
					<h2 class="truncate" title={collection?.name}>{collection?.name ?? $t("icon_library.title")}</h2>
					{#if collection}
						<div class="actions-menu">
							<button
								type="button"
								class="icon-button"
								aria-label={$t("icon_library.collection_options")}
								title={$t("icon_library.collection_options")}
								aria-expanded={menu === "collection"}
								disabled={busy}
								on:click={() => (menu = menu === "collection" ? null : "collection")}><DotsThree size={20} weight="bold" /></button
							>
							{#if menu === "collection"}
								<div class="action-list">
									<button type="button" on:click={() => showForm("rename_collection")}>{$t("icon_library.rename_collection")}</button>
									<button type="button" class="danger" on:click={() => markForRemoval("collection")}>{$t("icon_library.remove_collection")}</button>
								</div>
							{/if}
						</div>
					{/if}
				</div>
				<div class="import-actions">
					<button class="control" type="button" disabled={busy} on:click={() => directoryInput.click()}>
						<FolderSimple size={16} /><span>{$t("icon_library.import_folder")}</span>
					</button>
					<button class="control primary" type="button" disabled={busy} on:click={() => fileInput.click()}>
						<UploadSimple size={16} /><span>{$t("icon_library.import")}</span>
					</button>
				</div>
				<input
					bind:this={fileInput}
					type="file"
					accept=".svg,image/svg+xml"
					multiple
					hidden
					on:change={(event) => {
						void importFiles(Array.from(event.currentTarget.files ?? []));
						event.currentTarget.value = "";
					}}
				/>
				<input
					bind:this={directoryInput}
					use:directoryPicker
					type="file"
					multiple
					hidden
					on:change={(event) => {
						void importFiles(Array.from(event.currentTarget.files ?? []), true);
						event.currentTarget.value = "";
					}}
				/>
			</header>
			{#if form}
				<form class="inline-form" on:submit|preventDefault={submitName}>
					<label class="flex min-w-24 flex-1 flex-col gap-1">
						<span>{$t(form === "rename_icon" ? "icon_library.icon_name" : "icon_library.collection_name")}</span>
						<input class="library-input" bind:this={nameInput} bind:value={name} required maxlength="100" disabled={busy} />
					</label>
					<button class="control primary" type="submit" disabled={!name.trim() || busy}>{$t("icon_library.save")}</button>
					<button class="control" type="button" disabled={busy} on:click={() => (form = null)}>{$t("colour_picker.cancel")}</button>
				</form>
			{:else if confirmRemove}
				<div class="inline-form">
					<p class="flex-1 wrap-anywhere">
						{$t("icon_library.confirm_" + confirmRemove, {
							name: (confirmRemove === "collection" ? collection?.name : selected?.name)?.replaceAll("$", () => "$$") ?? "",
						})}
					</p>
					<button class="control" type="button" disabled={busy} on:click={() => (confirmRemove = null)}>{$t("colour_picker.cancel")}</button>
					<button class="control danger" type="button" disabled={busy} on:click={remove}>{$t("icon_library.remove")}</button>
				</div>
			{/if}
			{#if searchIndex.length}
				<div class="search-row" role="search" aria-label={searchLabel}>
					<span class="search-icon" aria-hidden="true"><MagnifyingGlass size={18} /></span>
					<input
						bind:this={searchInput}
						value={query}
						type="text"
						inputmode="search"
						autocomplete="off"
						spellcheck="false"
						on:input={(event) => search(event.currentTarget.value)}
						on:keydown={searchKeys}
						aria-label={searchLabel}
						placeholder={searchLabel}
					/>
					{#if query}
						<button
							class="search-clear"
							type="button"
							on:click={clearSearch}
							aria-label={$t("icon_library.clear_search")}
							title={$t("icon_library.clear_search")}
						>
							<X size={15} />
						</button>
					{/if}
				</div>
				<div class="category-filters" role="group" aria-label={$t("icon_library.categories")}>
					<button class="category-chip" type="button" aria-pressed={filter === "all"} on:click={() => chooseFilter("all")} disabled={busy}>
						{$t("icon_library.all")}
						<span class="count">{searching ? searchIndex.length : collectionIcons.length}</span>
					</button>
					<button class="category-chip" type="button" aria-pressed={filter === "recent"} on:click={() => chooseFilter("recent")} disabled={busy}>
						<ClockCounterClockwise size={15} aria-hidden="true" />
						{$t("icon_library.recent")}
						<span class="count">{recentIcons.length}</span>
					</button>
					{#each categoryIds as category (category)}
						{#if categoryCounts.has(category) || filter === category}
							<button class="category-chip" type="button" aria-pressed={filter === category} on:click={() => chooseFilter(category)} disabled={busy}>
								{$t("icon_library.category." + category)}
								<span class="count">{categoryCounts.get(category) ?? 0}</span>
							</button>
						{/if}
					{/each}
				</div>
			{/if}
			{#if searching || collection?.icons.length || filter !== "all"}
				<p class="search-count" role="status">
					{$t(
						searching
							? matches.length === 1
								? "icon_library.one_result"
								: "icon_library.results"
							: matches.length === 1
								? "icon_library.one_icon"
								: "icon_library.total_icons",
						{ count: matches.length },
					)}
				</p>
				<div class="results" bind:this={resultsPane}>
					{#if visibleIcons.length}
						<div class="icon-grid">
							{#each visibleIcons as { icon, collection: owner } (icon.id)}
								<button
									type="button"
									class="icon-card"
									class:active={icon.id === iconId}
									aria-pressed={icon.id === iconId}
									disabled={busy}
									title={icon.name}
									on:click={() => {
										iconId = icon.id;
										menu = null;
										form = null;
										confirmRemove = null;
									}}
									on:dblclick={apply}
								>
									<span class="icon-surface">
										{#if iconColour}
											<span class="icon-mask" style:background-color={iconColour} style:--icon-mask={'url("' + sourceFor(icon) + '")'} aria-hidden="true"
											></span>
										{:else}
											<img src={sourceFor(icon)} alt="" loading="lazy" decoding="async" draggable="false" />
										{/if}
									</span>
									<span class="icon-caption">
										<span class="truncate">{icon.name}</span>
										{#if (searching || filter === "recent") && collections.length > 1}<span class="icon-origin truncate" title={owner.name}>{owner.name}</span
											>{/if}
									</span>
								</button>
							{/each}
						</div>
						{#if matches.length > limit}
							<button class="control show-more" type="button" use:loadMoreOnScroll on:click={showNextPage}>{$t("icon_library.more")}</button>
						{/if}
					{:else}
						<div class="empty-search">
							<MagnifyingGlass size={22} />
							<p>{$t(filter === "recent" && !recentIcons.length ? "icon_library.no_recent" : "icon_library.no_results")}</p>
							{#if query}<button class="empty-link" type="button" on:click={clearSearch}>{$t("icon_library.clear_search")}</button>{/if}
						</div>
					{/if}
				</div>
			{:else}
				<div class="empty-catalog">
					<UploadSimple size={30} />
					<p>{busy ? $t("icon_library.working") : $t("icon_library.drop_files")}</p>
					{#if !busy}
						<button class="empty-link" type="button" on:click={() => fileInput.click()}>{$t("icon_library.browse_files")}</button>
					{/if}
				</div>
			{/if}
			{#if dragDepth > 0 && !busy}
				<div class="drop-hint" aria-hidden="true"><UploadSimple size={26} /><span>{$t("icon_library.drop_files")}</span></div>
			{/if}
		</div>

		<aside class="preview" aria-label={$t("icon_library.preview")}>
			<div class="preview-body">
				<h2>{$t("icon_library.preview")}</h2>
				<div class="preview-art"><slot name="preview"><ImageSquare size={30} /></slot></div>
				{#if selected}
					<p class="preview-name" title={selected.name}>{selected.name}</p>
					<button class="control change-colour" type="button" bind:this={colourButton} disabled={busy} on:click={onPickColour}>
						<span class="colour-sample" style:background-color={iconColour ?? defaultIconColour} aria-hidden="true"></span>
						{$t("colour_picker.title.icon")}
					</button>
					<div class="preview-size">
						<label>
							<span class="size-heading">
								<span>{$t("icon_library.icon_size")}</span>
								<span class="size-value" aria-hidden="true">{imageScale}%</span>
							</span>
							<input
								type="range"
								min="10"
								max="200"
								step="1"
								value={imageScale}
								aria-valuetext={imageScale + "%"}
								disabled={busy}
								on:input={(event) => (imageScale = event.currentTarget.valueAsNumber)}
							/>
						</label>
						{#if imageScale !== 100}
							<button class="empty-link" type="button" disabled={busy} on:click={() => (imageScale = 100)}>{$t("icon_library.reset_size")}</button>
						{/if}
					</div>
				{:else}
					<p class="preview-caption">{$t("icon_library.select_icon")}</p>
				{/if}
			</div>
			<div class="preview-actions">
				{#if selected}
					<div class="actions-menu icon-options">
						<button
							type="button"
							class="icon-button"
							title={$t("icon_library.icon_options")}
							aria-label={$t("icon_library.icon_options")}
							aria-expanded={menu === "icon"}
							disabled={busy}
							on:click={() => (menu = menu === "icon" ? null : "icon")}><DotsThree size={20} weight="bold" /></button
						>
						{#if menu === "icon"}
							<div class="action-list upwards">
								<button type="button" on:click={() => showForm("rename_icon")}>{$t("icon_library.rename_icon")}</button>
								<button type="button" class="danger" on:click={() => markForRemoval("icon")}>{$t("icon_library.remove_icon")}</button>
							</div>
						{/if}
					</div>
				{/if}
				<button class="control primary apply" type="button" disabled={!selected || busy} on:click={apply}>{$t("icon_library.apply")}</button>
			</div>
		</aside>
	</div>
	{#if imports || error}
		<div class="import-status">
			{#if !busy}
				<button
					class="icon-button dismiss-status"
					type="button"
					aria-label={$t("icon_library.dismiss_status")}
					on:click={() => {
						imports = null;
						error = "";
					}}><X size={16} /></button
				>
			{/if}
			{#if imports}
				{#if importing}
					<div class="progress">
						<span role="status">{$t("icon_library.progress", { done: imports.processed, total: imports.total })}</span>
						<progress value={imports.processed} max={imports.total} aria-label={$t("icon_library.import")} />
					</div>
				{:else}
					<p role="status">{$t("icon_library.imported", { count: imports.imported, total: imports.total })}</p>
					{#if imports.rejected.length}
						<details>
							<summary>{$t("icon_library.rejected", { count: imports.rejected.length })}</summary>
							<ul>
								{#each imports.rejected as file}
									<li>{describeRejected(file)}</li>
								{/each}
							</ul>
						</details>
					{/if}
				{/if}
			{/if}
			{#if error}<p role="alert" class="danger">{error}</p>{/if}
		</div>
	{/if}
</section>

<style>
	.library {
		color: #efefef;
		font-size: 0.8125rem;
	}

	.library-grid {
		display: grid;
		grid-template-columns: minmax(10.5rem, 0.9fr) minmax(0, 2.8fr) minmax(8rem, 0.9fr);
		min-height: min(24rem, 65vh);
	}

	.collections,
	.catalog,
	.preview {
		min-width: 0;
		padding: 0.875rem;
	}

	.collections,
	.preview {
		background: #292929;
	}

	.collections {
		border-right: 1px solid #4b4b4b;
	}
	.preview {
		border-left: 1px solid #4b4b4b;
	}
	.aside-title,
	.catalog-header,
	.preview-actions,
	.preview-body,
	.progress {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.aside-title,
	.catalog-header {
		justify-content: space-between;
	}
	.aside-title,
	.catalog-header {
		min-height: 2rem;
	}
	h2 {
		color: #fafafa;
		font-weight: 650;
		letter-spacing: -0.012em;
	}
	.catalog h2 {
		font-size: 1rem;
	}
	.collection-list {
		display: grid;
		gap: 0.25rem;
		max-height: 52vh;
		overflow: auto;
		margin-top: 0.5rem;
	}
	.collection-row {
		min-width: 0;
		display: grid;
		grid-template-columns: 1rem minmax(0, 1fr) auto;
		align-items: center;
		gap: 0.4rem;
		width: 100%;
		border-radius: 0.4rem;
		padding: 0.475rem 0.4rem;
		text-align: left;
	}
	.count {
		color: #bdbdbd;
		font-size: 0.6875rem;
		font-variant-numeric: tabular-nums;
	}
	.collection-row.active,
	.icon-card.active {
		background: #253c5c;
		color: #fff;
	}
	.collection-row:enabled:not(.active):hover,
	.icon-card:enabled:not(.active):hover {
		background: #454545;
	}

	.catalog {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		background: #343434;
	}
	.category-filters {
		display: flex;
		flex: none;
		gap: 0.35rem;
		min-width: 0;
		overflow-x: auto;
		padding: 0.1rem 0 0.3rem;
		scrollbar-width: thin;
		scrollbar-color: #777 #343434;
	}
	.category-chip {
		display: inline-flex;
		align-items: center;
		gap: 0.35rem;
		flex: none;
		min-height: 1.8rem;
		padding: 0.22rem 0.5rem;
		border: 1px solid #666;
		border-radius: 0.4rem;
		white-space: nowrap;
	}
	.category-chip:enabled:hover {
		background: #454545;
	}
	.category-chip[aria-pressed="true"] {
		background: #253c5c;
		border-color: #92bfff;
		color: #fff;
	}
	.import-actions {
		display: flex;
		flex-wrap: wrap;
		gap: 0.375rem;
	}
	.control,
	.icon-button {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 0.375rem;
		min-height: 2rem;
		border-radius: 0.4rem;
	}
	.control {
		border: 1px solid #666;
		padding: 0.25rem 0.55rem;
		white-space: nowrap;
		font-weight: 550;
	}
	.control.primary {
		color: #fff;
		background: #2457c7;
		border-color: #4371d2;
	}
	.icon-button {
		width: 2rem;
		color: #d4d4d4;
		flex: 0 0 auto;
	}
	.control:enabled:hover,
	.icon-button:enabled:hover {
		background: #505050;
	}
	.control.primary:enabled:hover {
		background: #2b60d3;
	}
	button:disabled {
		opacity: 0.5;
		cursor: default;
	}
	.library :is(button, input, summary):focus-visible {
		outline: 2px solid #93c5fd;
		outline-offset: -2px;
	}

	.actions-menu {
		position: relative;
	}
	.action-list {
		position: absolute;
		z-index: 2;
		top: calc(100% + 3px);
		left: 0;
		display: grid;
		min-width: max-content;
		padding: 0.25rem;
		background: #242424;
		border: 1px solid #626262;
		border-radius: 0.5rem;
		box-shadow: 0 5px 16px #0006;
	}
	.action-list.upwards {
		top: auto;
		bottom: calc(100% + 3px);
		left: auto;
		right: 0;
	}
	.action-list button {
		text-align: left;
		padding: 0.45rem 0.55rem;
		border-radius: 0.25rem;
	}
	.action-list button:hover {
		background: #414141;
	}
	.danger {
		color: #fca5a5;
	}

	.library-input {
		min-width: 0;
		border: 1px solid #646464;
		border-radius: 0.4rem;
		background: #252525;
		padding: 0.45rem 0.6rem;
	}
	.search-row {
		display: flex;
		align-items: center;
		gap: 0.65rem;
		min-width: 0;
		min-height: 2.5rem;
		padding: 0.25rem 0.45rem 0.25rem 0.7rem;
		border: 1px solid #656565;
		border-radius: 0.6rem;
		background: #242424;
	}
	.search-row:focus-within {
		border-color: #a8caff;
		box-shadow: 0 0 0 2px #a8caff26;
	}
	.search-icon {
		display: grid;
		place-items: center;
		flex: none;
		color: #bdbdbd;
	}
	.search-row input {
		width: 100%;
		min-width: 0;
		border: 0;
		background: transparent;
		padding: 0;
		box-shadow: none;
		outline: none;
		color: #f5f5f5;
	}
	.library .search-row input:focus-visible {
		outline: none;
	}
	.search-row input::placeholder {
		color: #bdbdbd;
	}
	.search-clear {
		display: grid;
		place-items: center;
		flex: none;
		width: 1.75rem;
		height: 1.75rem;
		border-radius: 0.35rem;
		color: #d5d5d5;
	}
	.search-clear:hover {
		background: #484848;
		color: #fff;
	}
	.search-count {
		color: #c6c6c6;
		font-size: 0.75rem;
		font-variant-numeric: tabular-nums;
	}

	.inline-form {
		display: flex;
		align-items: end;
		flex-wrap: wrap;
		gap: 0.5rem;
	}

	.results {
		max-height: 48vh;
		overflow: auto;
		scrollbar-color: #666 #343434;
	}
	.icon-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(4.75rem, 1fr));
		gap: 0.375rem;
	}
	.icon-card {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		justify-items: center;
		gap: 0.4rem;
		min-width: 0;
		padding: 0.55rem 0.2rem;
		border: 1px solid transparent;
		border-radius: 0.45rem;
		font-size: 0.6875rem;
	}
	.icon-card.active {
		border-color: #638fd8;
	}
	.icon-caption {
		display: grid;
		width: 100%;
		min-width: 0;
		gap: 0.1rem;
	}
	.icon-origin {
		color: #c1c4cb;
		font-size: 0.625rem;
	}
	.icon-surface {
		display: grid;
		place-items: center;
		width: 2.6rem;
		height: 2.6rem;
		border-radius: 0.4rem;
		background: linear-gradient(var(--key-background), var(--key-background)) #141414;
	}
	.transparent-background .icon-surface {
		background: repeating-conic-gradient(#909090 0% 25%, #737373 0% 50%) 0 0 / 0.5rem 0.5rem;
	}
	.icon-surface img,
	.icon-mask {
		width: 1.8rem;
		height: 1.8rem;
		object-fit: contain;
	}
	.icon-mask {
		-webkit-mask: var(--icon-mask) center / contain no-repeat;
		mask: var(--icon-mask) center / contain no-repeat;
		mask-mode: alpha;
	}
	.show-more {
		margin: 0.625rem auto 0;
		display: flex;
	}
	.empty-search {
		display: grid;
		place-items: center;
		gap: 0.55rem;
		text-align: center;
		padding: 2rem 0.5rem;
		color: #c6c6c6;
	}
	.empty-catalog,
	.drop-hint {
		display: grid;
		place-content: center;
		justify-items: center;
		gap: 0.5rem;
		flex: 1;
		min-height: 6rem;
		padding: 1rem;
		border: 1px dashed #777;
		border-radius: 0.55rem;
		text-align: center;
	}
	.empty-catalog p {
		font-weight: 600;
	}
	.empty-link {
		color: #aed0fb;
		text-decoration: underline;
		text-underline-offset: 0.2em;
	}
	.drop-hint {
		position: absolute;
		z-index: 3;
		inset: 0.45rem;
		border-color: #93c5fd;
		background: #253c5c;
		pointer-events: none;
	}
	.preview {
		display: flex;
		flex-direction: column;
		justify-content: space-between;
		gap: 1rem;
	}
	.preview-body {
		flex-direction: column;
	}
	.preview-art {
		display: grid;
		place-items: center;
		width: 100%;
		max-width: 8rem;
	}
	.preview-name,
	.preview-caption {
		width: 100%;
		text-align: center;
		overflow-wrap: anywhere;
	}
	.preview-name {
		font-weight: 600;
	}
	.preview-caption {
		color: #c4c4c4;
	}
	.change-colour {
		max-width: 100%;
		white-space: normal;
	}
	.colour-sample {
		width: 0.75rem;
		height: 0.75rem;
		border: 1px solid #aaa;
		border-radius: 50%;
	}

	.preview-size {
		align-self: stretch;
		margin-top: 0.2rem;
		padding-top: 0.5rem;
		border-top: 1px solid #525252;
	}
	.size-heading {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 0.35rem;
		margin-bottom: 0.15rem;
	}
	.size-value {
		color: #a8caff;
		font-variant-numeric: tabular-nums;
	}
	.preview-size input {
		width: 100%;
		accent-color: #93bafa;
		vertical-align: middle;
	}
	.preview-size button {
		margin-top: 0.25rem;
		font-size: 0.75rem;
	}

	.preview-actions .apply {
		flex: 1;
	}
	.import-status {
		position: relative;
		padding: 0.65rem 2.65rem 0.65rem 1rem;
		background: #292929;
		border-top: 1px solid #4b4b4b;
	}
	.dismiss-status {
		position: absolute;
		top: 0.25rem;
		right: 0.5rem;
	}
	.import-status details {
		margin-top: 0.25rem;
		color: #ddd;
	}
	.import-status ul {
		max-height: 6rem;
		overflow: auto;
		padding-left: 1.25rem;
		list-style: disc;
		overflow-wrap: anywhere;
	}
	.import-status .progress {
		flex-wrap: wrap;
		font-variant-numeric: tabular-nums;
	}
	progress {
		flex: 1;
		min-width: 5rem;
		accent-color: #93c5fd;
	}

	@media (max-width: 750px) {
		.library-grid {
			grid-template-columns: minmax(8.25rem, 0.95fr) minmax(0, 3fr);
			grid-template-rows: minmax(0, 1fr) auto;
		}
		.collections,
		.catalog,
		.preview {
			padding: 0.65rem;
		}
		.catalog-header {
			flex-wrap: wrap;
		}
		.preview {
			grid-column: 1 / -1;
			flex-direction: row;
			align-items: center;
			border: 0;
			border-top: 1px solid #4b4b4b;
		}
		.preview-body {
			width: min(100%, 25rem);
			display: grid;
			grid-template-columns: 2.75rem minmax(0, 1fr);
			column-gap: 0.65rem;
			row-gap: 0.1rem;
		}
		.preview-art {
			grid-area: 1 / 1 / span 2 / 2;
		}
		.preview-size,
		.change-colour {
			grid-column: 2;
		}
		.change-colour {
			justify-self: start;
			margin-top: 0.25rem;
		}
		.preview-name,
		.preview-caption {
			text-align: left;
		}
		.results {
			max-height: 43vh;
		}
	}
</style>
