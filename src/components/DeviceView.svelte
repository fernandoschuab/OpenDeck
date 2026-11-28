<script lang="ts">
	import type { ActionInstance } from "$lib/ActionInstance";
	import type { Context } from "$lib/Context";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import { pageAt, pagesIn, type Profile } from "$lib/Profile";
	import type { CopiedItem } from "$lib/propertyInspector";

	import FolderBar from "./FolderBar.svelte";
	import Key from "./Key.svelte";
	import PageBar from "./PageBar.svelte";

	import { t } from "$lib/i18n";
	import { inspectedInstance, inspectedParentAction } from "$lib/propertyInspector";

	import { invoke } from "@tauri-apps/api/core";

	export let device: DeviceInfo;
	export let profile: Profile;
	export let selectedPage: number = 0;
	export let selectedFolder: number | undefined = undefined;

	export let selectedDevice: string;

	$: pages = pagesIn(profile, selectedFolder);
	$: currentPage = pages[selectedPage] ?? pages[0] ?? profile.pages[0];
	$: location = { device: device.id, profile: profile.id, folder: selectedFolder, page: currentPage.id ?? selectedPage };

	function handleDragStart({ dataTransfer }: DragEvent, controller: string, position: number) {
		if (!dataTransfer) return;
		dataTransfer.effectAllowed = "move";
		dataTransfer.setData("controller", controller);
		dataTransfer.setData("context", JSON.stringify({ ...location, controller, position }));
	}

	function handleDragOver(event: DragEvent) {
		event.preventDefault();
		if (!event.dataTransfer) return;
		if (event.dataTransfer.types.includes("action")) event.dataTransfer.dropEffect = "copy";
		else if (event.dataTransfer.types.includes("controller")) event.dataTransfer.dropEffect = "move";
	}

	async function handleDrop({ dataTransfer }: DragEvent, controller: string, position: number) {
		const context: Context = { ...location, controller, position };
		let array = controller == "Encoder" ? currentPage.sliders : controller == "Infobar" ? currentPage.infobars : currentPage.keys;
		if (dataTransfer?.getData("action")) {
			let action = JSON.parse(dataTransfer?.getData("action"));
			if (array[position] || (selectedFolder !== undefined && action.uuid === "opendeck.openfolder")) {
				return;
			}
			array[position] = await invoke("create_instance", { context, action });
			profile = profile;
		} else if (dataTransfer?.getData("controller")) {
			const raw = dataTransfer.getData("context");
			if (!raw) return;
			const source: Context = JSON.parse(raw);
			if (source.device !== device.id || source.profile !== profile.id) return;
			const oldPage = pageAt(profile, source);
			if (!oldPage) return;
			const oldArray = source.controller === "Encoder" ? oldPage.sliders : source.controller === "Infobar" ? oldPage.infobars : oldPage.keys;
			let response: ActionInstance = await invoke("move_instance", {
				source,
				destination: context,
				retain: false,
			});
			if (response) {
				array[position] = response;
				oldArray[source.position] = null;
				profile = profile;
			}
		}
	}

	async function handlePaste(item: CopiedItem, destination: Context) {
		const targetPage = pageAt(profile, destination);
		if (!targetPage) return;
		let array = destination.controller == "Encoder" ? targetPage.sliders : destination.controller == "Infobar" ? targetPage.infobars : targetPage.keys;

		if (item.type == "action") {
			if (array[destination.position]) return;
			array[destination.position] = await invoke("create_instance", { context: destination, action: item.action });
			profile = profile;
			return;
		}

		let response: ActionInstance = await invoke("move_instance", { source: item.source, destination, retain: true });
		if (response) {
			array[destination.position] = response;
			profile = profile;
		}
	}

	$: overflowsX = Math.max(device.columns, device.encoders, device.touchpoints) > 8;
	$: overflowsY = device.rows + Math.min(device.encoders, 1) + Math.min(device.touchpoints, 1) > 4;

	// Grid navigation: track focused cell and compute row lengths for arrow key movement.
	let focusedRow = 0;
	let focusedCol = 0;

	$: gridRowLengths = [
		...Array(device.rows).fill(device.columns),
		...(device.encoders > 0 ? [device.encoders] : []),
		...(device.touchpoints > 0 || device.infobars > 0 ? [device.touchpoints + device.infobars] : []),
	];
	$: encoderRowIndex = device.rows;
	$: touchpointRowIndex = device.rows + (device.encoders > 0 ? 1 : 0);
	$: keypadRowWidth = device.columns * 132;

	function flatIndexFromRowCol(row: number, col: number): number {
		let index = 0;
		for (let r = 0; r < row; r++) index += gridRowLengths[r];
		return index + col;
	}

	function rowColFromFlatIndex(flatIndex: number): [number, number] {
		let remaining = flatIndex;
		for (let r = 0; r < gridRowLengths.length; r++) {
			if (remaining < gridRowLengths[r]) return [r, remaining];
			remaining -= gridRowLengths[r];
		}
		return [0, 0];
	}

	function handleGridKeydown(event: KeyboardEvent) {
		const target = event.target as HTMLElement;
		if (target.getAttribute("role") !== "gridcell") return;
		if (!["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Home", "End"].includes(event.key)) return;

		event.preventDefault();
		event.stopPropagation();

		let newRow = focusedRow;
		let newCol = focusedCol;

		switch (event.key) {
			case "ArrowRight":
				newCol = Math.min(focusedCol + 1, gridRowLengths[focusedRow] - 1);
				break;
			case "ArrowLeft":
				newCol = Math.max(focusedCol - 1, 0);
				break;
			case "ArrowDown":
				newRow = Math.min(focusedRow + 1, gridRowLengths.length - 1);
				newCol = Math.min(focusedCol, gridRowLengths[newRow] - 1);
				break;
			case "ArrowUp":
				newRow = Math.max(focusedRow - 1, 0);
				newCol = Math.min(focusedCol, gridRowLengths[newRow] - 1);
				break;
			case "Home":
				newCol = 0;
				break;
			case "End":
				newCol = gridRowLengths[focusedRow] - 1;
				break;
		}

		if (newRow === focusedRow && newCol === focusedCol) return;

		focusedRow = newRow;
		focusedCol = newCol;

		const grid = event.currentTarget as HTMLElement;
		const cells = grid.querySelectorAll("[role='gridcell']");
		(cells[flatIndexFromRowCol(newRow, newCol)] as HTMLElement)?.focus();
	}

	function handleGridFocusin(event: FocusEvent) {
		const grid = event.currentTarget as HTMLElement;
		const cells = Array.from(grid.querySelectorAll("[role='gridcell']"));
		const index = cells.indexOf(event.target as Element);
		if (index === -1) return;
		[focusedRow, focusedCol] = rowColFromFlatIndex(index);
	}
</script>

{#key device}
	<span id="grid-description" class="sr-only">{$t("device_view.grid_description")}</span>
	<div
		class="flex flex-col justify-center grow px-16 py-6 overflow-auto"
		class:items-center={device.columns <= 9}
		class:hidden={$inspectedParentAction || selectedDevice != device.id}
		class:device-fade-x={overflowsX && !overflowsY}
		class:device-fade-y={overflowsY && !overflowsX}
		class:device-fade-xy={overflowsX && overflowsY}
		role="grid"
		aria-label={device.name}
		aria-describedby="grid-description"
		tabindex="-1"
		on:click={() => inspectedInstance.set(null)}
		on:keyup={() => inspectedInstance.set(null)}
		on:keydown|capture={handleGridKeydown}
		on:focusin={handleGridFocusin}
	>
		{#key `${profile.id}/${selectedFolder ?? "root"}/${location.page}`}
			<div class="flex flex-col" role="rowgroup">
				{#each { length: device.rows } as _, r}
					<div class="flex flex-row" role="row">
						{#each { length: device.columns } as _, c}
							{#if selectedFolder !== undefined && r === 0 && c === 0}
								<Key
									context={{ ...location, controller: "Keypad", position: 0 }}
									inslot={null}
									folderBack={$t("folders.back")}
									onBack={() => invoke("exit_folder", { device: device.id, profileId: profile.id, folder: selectedFolder })}
									size={device.id.startsWith("sd-") && device.rows == 4 && device.columns == 8 ? 192 : 144}
									tabindex={focusedRow === r && focusedCol === c ? 0 : -1}
								/>
							{:else}
								<Key
									context={{ ...location, controller: "Keypad", position: r * device.columns + c }}
									bind:inslot={currentPage.keys[r * device.columns + c]}
									folderName={profile.folders[currentPage.keys[r * device.columns + c]?.settings?.folder]?.name}
									on:dragover={handleDragOver}
									on:drop={(event) => handleDrop(event, "Keypad", r * device.columns + c)}
									on:dragstart={(event) => handleDragStart(event, "Keypad", r * device.columns + c)}
									{handlePaste}
									size={device.id.startsWith("sd-") && device.rows == 4 && device.columns == 8 ? 192 : 144}
									label="{$t('device_view.key')} {String.fromCharCode(65 + r)}{c + 1}"
									tabindex={focusedRow === r && focusedCol === c ? 0 : -1}
								/>
							{/if}
						{/each}
					</div>
				{/each}
			</div>

			<div class="flex flex-row justify-between" role="row" style={`width: ${keypadRowWidth}px;`}>
				{#each { length: device.encoders } as _, i}
					<Key
						context={{ ...location, controller: "Encoder", position: i }}
						bind:inslot={currentPage.sliders[i]}
						on:dragover={handleDragOver}
						on:drop={(event) => handleDrop(event, "Encoder", i)}
						on:dragstart={(event) => handleDragStart(event, "Encoder", i)}
						{handlePaste}
						size={device.id.startsWith("sd-") && device.rows == 4 && device.columns == 8 ? 192 : 144}
						label="{$t('device_view.encoder')} {i + 1}"
						tabindex={focusedRow === encoderRowIndex && focusedCol === i ? 0 : -1}
					/>
				{/each}
			</div>

			<div class="flex flex-row items-center" role="row">
				{#each { length: device.touchpoints } as _, i}
					<!-- On the Stream Deck Neo, the infobar display sits physically between the two touchpoints. -->
					{#if device.infobars > 0 && i === 1}
						{#each { length: device.infobars } as _, j}
							<div class="px-3.5 py-[3.5px]">
								<Key
									context={{ ...location, controller: "Infobar", position: j }}
									bind:inslot={currentPage.infobars[j]}
									on:dragover={handleDragOver}
									on:drop={(event) => handleDrop(event, "Infobar", j)}
									on:dragstart={(event) => handleDragStart(event, "Infobar", j)}
									{handlePaste}
									size={device.id.startsWith("sd-") && device.rows == 4 && device.columns == 8 ? 192 : 144}
									width={248}
									height={58}
								/>
							</div>
						{/each}
					{/if}
					{#if selectedFolder !== undefined && device.rows * device.columns === 0 && i === 0}
						<Key
							context={{ ...location, controller: "Keypad", position: 0 }}
							inslot={null}
							folderBack={$t("folders.back")}
							onBack={() => invoke("exit_folder", { device: device.id, profileId: profile.id, folder: selectedFolder })}
							tabindex={focusedRow === touchpointRowIndex && focusedCol === i ? 0 : -1}
						/>
					{:else}
						<Key
							context={{ ...location, controller: "Keypad", position: device.rows * device.columns + i }}
							bind:inslot={currentPage.keys[device.rows * device.columns + i]}
							on:dragover={handleDragOver}
							on:drop={(event) => handleDrop(event, "Keypad", device.rows * device.columns + i)}
							on:dragstart={(event) => handleDragStart(event, "Keypad", device.rows * device.columns + i)}
							{handlePaste}
							size={device.id.startsWith("sd-") && device.rows == 4 && device.columns == 8 ? 192 : 144}
							isTouchPoint
							label="{$t('device_view.touchpoint')} {i + 1}"
							tabindex={focusedRow === touchpointRowIndex && focusedCol === i ? 0 : -1}
						/>
					{/if}
				{/each}
			</div>
		{/key}
	</div>
	{#if !$inspectedParentAction && selectedDevice == device.id}
		{#key profile.id}
			<FolderBar {device} bind:profile {selectedFolder} />
		{/key}
		{#key selectedFolder}
			<PageBar {device} bind:profile bind:selectedPage folder={selectedFolder} />
		{/key}
	{/if}
{/key}

<style>
	.device-fade-x {
		mask-image: linear-gradient(to right, transparent, black 7.5rem, black calc(100% - 7.5rem), transparent);
	}
	.device-fade-y {
		mask-image: linear-gradient(to bottom, transparent, black 7.5rem, black calc(100% - 7.5rem), transparent);
	}
	.device-fade-xy {
		mask-image:
			linear-gradient(to right, transparent, black 7.5rem, black calc(100% - 7.5rem), transparent),
			linear-gradient(to bottom, transparent, black 7.5rem, black calc(100% - 7.5rem), transparent);
		mask-composite: intersect;
	}
</style>
