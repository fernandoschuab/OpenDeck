<script lang="ts">
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Page, Profile } from "$lib/Profile";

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

	const MAX_PAGES = 10;
	let editingPage: number | null = null;
	let editName = "";
	let editInput: HTMLInputElement;
	let contextMenuPage: number | null = null;
	let contextMenuPos = { x: 0, y: 0 };
	let hoverTimer: ReturnType<typeof setTimeout> | null = null;
	let tabListEl: HTMLDivElement;

	function clearSelection() {
		$inspectedInstance = null;
		$inspectedParentAction = null;
		$openContextMenu = null;
		contextMenuPage = null;
	}

	async function selectPage(index: number) {
		if (index < 0 || index >= profile.pages.length || index === selectedPage) return;
		clearSelection();
		selectedPage = await invoke<number>("set_selected_page", { device: device.id, page: index });
	}

	async function addPage() {
		if (profile.pages.length >= MAX_PAGES) return;
		clearSelection();
		const updated = await invoke<Profile>("create_page", { device: device.id, name: null });
		profile = updated;
		selectedPage = updated.pages.length - 1;
	}

	function pageHasActions(page: Page): boolean {
		return page.keys.some(Boolean) || page.sliders.some(Boolean) || page.infobars.some(Boolean);
	}

	async function removePage(index: number) {
		if (profile.pages.length <= 1) return;
		contextMenuPage = null;
		const page = profile.pages[index];
		if (page && pageHasActions(page)) {
			const label = page.name ? `${index + 1} · ${page.name}` : `${index + 1}`;
			const confirmed = await ask($t("page_bar.delete_confirm", { name: label }), {
				title: $t("page_bar.delete_title"),
				kind: "warning",
			});
			if (!confirmed) return;
		}
		clearSelection();
		const updated = await invoke<Profile>("delete_page", { device: device.id, page: index });
		profile = updated;
		if (selectedPage >= updated.pages.length) {
			selectedPage = updated.pages.length - 1;
		}
	}

	async function startRename(index: number) {
		contextMenuPage = null;
		editingPage = index;
		editName = profile.pages[index]?.name ?? "";
		await tick();
		editInput?.focus();
		editInput?.select();
	}

	async function commitRename() {
		if (editingPage === null) return;
		const idx = editingPage;
		editingPage = null;
		const updated = await invoke<Profile>("rename_page", {
			device: device.id,
			page: idx,
			name: editName.trim() || null,
		});
		profile = updated;
	}

	async function reorderPage(fromPage: number, toPage: number) {
		if (fromPage === toPage || toPage < 0 || toPage >= profile.pages.length) return;
		contextMenuPage = null;
		clearSelection();
		profile = await invoke<Profile>("reorder_pages", { device: device.id, fromPage, toPage });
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
			const next = (index + 1) % profile.pages.length;
			(tabListEl?.querySelectorAll("[role='tab']")[next] as HTMLElement)?.focus();
			selectPage(next);
		} else if (event.key === "ArrowLeft") {
			event.preventDefault();
			const prev = (index - 1 + profile.pages.length) % profile.pages.length;
			(tabListEl?.querySelectorAll("[role='tab']")[prev] as HTMLElement)?.focus();
			selectPage(prev);
		} else if (event.key === "F2") {
			event.preventDefault();
			startRename(index);
		} else if (event.key === "Delete" && profile.pages.length > 1) {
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

<div class="flex flex-row items-center justify-center gap-1.5 px-4 pb-3 pt-1 select-none" bind:this={tabListEl} role="tablist" aria-label={$t("page_bar.label")}>
	{#each profile.pages as page, index}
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
					draggable={profile.pages.length > 1}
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
		disabled={profile.pages.length >= MAX_PAGES}
		title={$t("page_bar.add")}
		aria-label={$t("page_bar.add")}
		class="p-1.5 rounded-md border border-neutral-700 bg-neutral-800 text-neutral-300 hover:bg-neutral-700 disabled:opacity-40 disabled:cursor-not-allowed transition-colors cursor-pointer"
		on:click|stopPropagation={addPage}
	>
		<Plus size={14} />
	</button>
</div>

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
		{#if menuPage < profile.pages.length - 1}
			<button class="flex items-center gap-2 w-full px-3 py-2 hover:bg-neutral-700 cursor-pointer" on:click={() => reorderPage(menuPage, menuPage + 1)}>
				<span>{$t("page_bar.move_right")}</span>
			</button>
		{/if}
		{#if profile.pages.length > 1}
			<button class="flex items-center gap-2 w-full px-3 py-2 text-red-400 hover:bg-neutral-700 rounded-b-lg cursor-pointer" on:click={() => removePage(menuPage)}>
				<Trash size={14} />
				<span>{$t("page_bar.delete")}</span>
			</button>
		{/if}
	</div>
{/if}
