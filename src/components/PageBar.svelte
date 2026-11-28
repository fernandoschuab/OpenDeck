<script lang="ts">
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import { foldersRemovedWithKeys, pageHasActions, pagesIn, type Profile } from "$lib/Profile";

	import Plus from "phosphor-svelte/lib/Plus";
	import Trash from "phosphor-svelte/lib/Trash";
	import Pencil from "phosphor-svelte/lib/Pencil";

	import { t } from "$lib/i18n";
	import { inspectedInstance, inspectedParentAction, openContextMenu } from "$lib/propertyInspector";

	import { invoke } from "@tauri-apps/api/core";
	import { ask } from "@tauri-apps/plugin-dialog";
	import { tick } from "svelte";

	export let device: DeviceInfo;
	export let profile: Profile;
	export let selectedPage: number;
	export let folder: number | undefined;

	$: pages = pagesIn(profile, folder);

	const MAX_PAGES = 10;
	let editingPage: number | null = null;
	let editName = "";
	let editInput: HTMLInputElement;
	let contextMenuPage: number | null = null;
	let contextMenuPos = { x: 0, y: 0 };
	let hoverTimer: ReturnType<typeof setTimeout> | null = null;
	let tabListEl: HTMLDivElement;
	let busy = false;
	let error = "";

	async function run(action: () => Promise<void>) {
		if (busy) return;
		busy = true;
		error = "";
		try {
			await action();
		} catch (cause) {
			console.error("Page operation failed", cause);
			error = $t("page_bar.error");
		} finally {
			busy = false;
		}
	}

	function clearSelection() {
		$inspectedInstance = null;
		$inspectedParentAction = null;
		$openContextMenu = null;
		contextMenuPage = null;
	}

	async function selectPage(index: number) {
		if (index < 0 || index >= pages.length || index === selectedPage) return;
		clearSelection();
		await run(async () => {
			await invoke("set_selected_page", { device: device.id, profileId: profile.id, page: index, folder: folder ?? null });
		});
	}

	async function addPage() {
		if (pages.length >= MAX_PAGES) return;
		clearSelection();
		await run(async () => {
			profile = await invoke<Profile>("create_page", { device: device.id, profileId: profile.id, name: null, folder: folder ?? null });
		});
	}

	async function removePage(index: number) {
		if (pages.length <= 1) return;
		contextMenuPage = null;
		const page = pages[index];
		if (!page) return;
		const profileId = profile.id;
		const pageFolder = folder;
		const confirmedFolders = folder === undefined ? foldersRemovedWithKeys(profile, page.keys) : [];
		await run(async () => {
			if (pageHasActions(page)) {
				const name = page.name ? `${index + 1} · ${page.name}` : `${index + 1}`;
				const names = confirmedFolders.map((id) => profile.folders[id].name).join(", ");
				const prompt = confirmedFolders.length
					? $t("folders.delete_page_confirm", { name, folders: names })
					: $t("page_bar.delete_confirm", { name });
				if (!(await ask(prompt, { title: $t("page_bar.delete_title"), kind: "warning" }))) return;
			}
			clearSelection();
			profile = await invoke<Profile>("delete_page", { device: device.id, profileId, page: index, folder: pageFolder ?? null, confirmedFolders });
		});
	}

	async function startRename(index: number) {
		contextMenuPage = null;
		editingPage = index;
		editName = pages[index]?.name ?? "";
		await tick();
		editInput?.focus();
		editInput?.select();
	}

	async function commitRename() {
		if (editingPage === null) return;
		const idx = editingPage;
		editingPage = null;
		await run(async () => {
			profile = await invoke<Profile>("rename_page", {
				device: device.id,
				profileId: profile.id,
				page: idx,
				folder: folder ?? null,
				name: editName.trim() || null,
			});
		});
	}

	async function reorderPage(fromPage: number, toPage: number) {
		if (fromPage === toPage || toPage < 0 || toPage >= pages.length) return;
		contextMenuPage = null;
		clearSelection();
		await run(async () => {
			profile = await invoke<Profile>("reorder_pages", { device: device.id, profileId: profile.id, fromPage, toPage, folder: folder ?? null });
		});
	}

	function handleTabDragStart(event: DragEvent, index: number) {
		if (!event.dataTransfer) return;
		event.dataTransfer.effectAllowed = "move";
		event.dataTransfer.setData("opendeck_page_index", index.toString());
	}

	function handleTabDragOver(event: DragEvent, index: number) {
		event.preventDefault();
		if (!event.dataTransfer) return;
		if (event.dataTransfer.types.includes("opendeck_page_index")) {
			event.dataTransfer.dropEffect = "move";
			return;
		}
		if ((event.dataTransfer.types.includes("controller") || event.dataTransfer.types.includes("action")) && index !== selectedPage) {
			event.dataTransfer.dropEffect = "move";
			if (!hoverTimer) {
				hoverTimer = setTimeout(() => {
					hoverTimer = null;
					selectPage(index);
				}, 350);
			}
		}
	}

	function handleTabDragLeave() {
		if (hoverTimer) {
			clearTimeout(hoverTimer);
			hoverTimer = null;
		}
	}

	async function handleTabDrop(event: DragEvent, index: number) {
		handleTabDragLeave();
		const fromRaw = event.dataTransfer?.getData("opendeck_page_index");
		if (fromRaw !== undefined && fromRaw !== "") {
			const fromIndex = parseInt(fromRaw, 10);
			if (!Number.isNaN(fromIndex)) {
				await reorderPage(fromIndex, index);
			}
		}
	}

	function handleTabKeydown(event: KeyboardEvent, index: number) {
		if (editingPage !== null) return;
		if (event.key === "ArrowRight") {
			event.preventDefault();
			const next = (index + 1) % pages.length;
			(tabListEl?.querySelectorAll("[role='tab']")[next] as HTMLElement)?.focus();
			selectPage(next);
		} else if (event.key === "ArrowLeft") {
			event.preventDefault();
			const prev = (index - 1 + pages.length) % pages.length;
			(tabListEl?.querySelectorAll("[role='tab']")[prev] as HTMLElement)?.focus();
			selectPage(prev);
		} else if (event.key === "F2") {
			event.preventDefault();
			startRename(index);
		} else if (event.key === "Delete" && pages.length > 1) {
			event.preventDefault();
			removePage(index);
		}
	}
</script>

<svelte:window
	on:click={() => (contextMenuPage = null)}
	on:keydown={(e) => {
		if (e.key === "Escape") {
			contextMenuPage = null;
			editingPage = null;
		}
	}}
/>

<div
	class="flex flex-wrap items-center justify-center gap-1.5 px-4 pb-3 pt-1 select-none"
	bind:this={tabListEl}
	role="tablist"
	aria-label={$t("page_bar.label")}
>
	{#each pages as page, index}
		{#if editingPage === index}
			<input
				bind:this={editInput}
				bind:value={editName}
				placeholder={$t("page_bar.rename_placeholder")}
				class="w-28 px-2.5 py-1 text-xs font-medium text-neutral-200 bg-neutral-700 border border-blue-500 rounded-md outline-none"
				on:blur={commitRename}
				on:keydown={(e) => {
					if (e.key === "Enter") commitRename();
					else if (e.key === "Escape") editingPage = null;
				}}
			/>
		{:else}
			<div class="relative flex items-center group">
				<button
					type="button"
					role="tab"
					aria-selected={selectedPage === index}
					aria-label={page.name ? `${$t("page_bar.page_n", { n: index + 1 })}: ${page.name}` : $t("page_bar.page_n", { n: index + 1 })}
					tabindex={selectedPage === index ? 0 : -1}
					draggable={pages.length > 1}
					class="px-3 py-1 text-xs font-medium rounded-md border transition-colors cursor-pointer {selectedPage === index
						? 'bg-neutral-700 text-white border-blue-500'
						: 'bg-neutral-800 text-neutral-400 border-neutral-700 hover:bg-neutral-700/70 hover:text-neutral-200'}"
					on:click|stopPropagation={() => selectPage(index)}
					on:dblclick|stopPropagation={() => startRename(index)}
					on:contextmenu|preventDefault|stopPropagation={(e) => {
						contextMenuPage = index;
						contextMenuPos = { x: e.clientX, y: e.clientY };
					}}
					on:dragstart={(e) => handleTabDragStart(e, index)}
					on:dragover={(e) => handleTabDragOver(e, index)}
					on:dragleave={handleTabDragLeave}
					on:drop={(e) => handleTabDrop(e, index)}
					on:keydown={(e) => handleTabKeydown(e, index)}
				>
					{page.name ? `${index + 1} · ${page.name}` : `${index + 1}`}
				</button>
			</div>
		{/if}
	{/each}

	<button
		type="button"
		disabled={busy || pages.length >= MAX_PAGES}
		title={$t("page_bar.add")}
		aria-label={$t("page_bar.add")}
		class="p-1.5 rounded-md border border-neutral-700 bg-neutral-800 text-neutral-300 hover:bg-neutral-700 disabled:opacity-40 disabled:cursor-not-allowed transition-colors cursor-pointer"
		on:click|stopPropagation={addPage}
	>
		<Plus size={14} />
	</button>
</div>

{#if error}
	<p role="alert" class="px-4 pb-2 text-center text-sm text-red-300">{error}</p>
{/if}

{#if contextMenuPage !== null}
	{@const menuPage = contextMenuPage}
	<div
		role="menu"
		tabindex="-1"
		class="fixed w-44 text-xs font-medium text-neutral-200 bg-neutral-800 border border-neutral-600 rounded-lg shadow-lg divide-y divide-neutral-700 z-30"
		style={`left: ${contextMenuPos.x}px; top: ${contextMenuPos.y - 10}px; transform: translateY(-100%);`}
		on:click|stopPropagation
		on:keydown={(e) => {
			if (e.key === "Escape") contextMenuPage = null;
		}}
	>
		<button class="flex items-center gap-2 w-full px-3 py-2 hover:bg-neutral-700 rounded-t-lg cursor-pointer" on:click={() => startRename(menuPage)}>
			<Pencil size={14} />
			<span>{$t("page_bar.rename")}</span>
		</button>
		{#if menuPage > 0}
			<button class="flex items-center gap-2 w-full px-3 py-2 hover:bg-neutral-700 cursor-pointer" on:click={() => reorderPage(menuPage, menuPage - 1)}>
				<span>{$t("page_bar.move_left")}</span>
			</button>
		{/if}
		{#if menuPage < pages.length - 1}
			<button class="flex items-center gap-2 w-full px-3 py-2 hover:bg-neutral-700 cursor-pointer" on:click={() => reorderPage(menuPage, menuPage + 1)}>
				<span>{$t("page_bar.move_right")}</span>
			</button>
		{/if}
		{#if pages.length > 1}
			<button
				class="flex items-center gap-2 w-full px-3 py-2 text-red-400 hover:bg-neutral-700 rounded-b-lg cursor-pointer"
				on:click={() => removePage(menuPage)}
			>
				<Trash size={14} />
				<span>{$t("page_bar.delete")}</span>
			</button>
		{/if}
	</div>
{/if}
