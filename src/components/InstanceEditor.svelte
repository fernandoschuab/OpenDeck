<script lang="ts">
	import type { ActionInstance } from "$lib/ActionInstance";
	import type { ActionState } from "$lib/ActionState";
	import ActionColorPicker from "./ActionColorPicker.svelte";
	import IconLibrary from "./IconLibrary.svelte";
	import X from "phosphor-svelte/lib/X";

	import { defaultIconColour } from "$lib/actionColours";
	import { t } from "$lib/i18n";
	import { fitIconImage, getImage, renderImage, resizeImage } from "$lib/rendererHelper";

	import { invoke } from "@tauri-apps/api/core";
	import { onDestroy, onMount, tick } from "svelte";

	export let instance: ActionInstance;
	export let showEditor: boolean;

	const targets = ["icon", "background"] as const;
	const colourFields = {
		icon: "icon_colour",
		background: "background_colour",
		text: "colour",
		stroke: "stroke_colour",
	} as const;
	type ColourTarget = keyof typeof colourFields;

	let state = 0;
	let picker: ColourTarget | null = null;
	let initialColour: string | null = null;
	let draft: string | null = null;
	let pending = false;
	let colourError = "";
	const colourButtons: Partial<Record<ColourTarget, HTMLButtonElement>> = {};
	let frame = 0;
	let libraryOpen = false;
	let libraryBusy = false;
	let libraryCollection = "";
	let appearanceTab: HTMLButtonElement;
	let libraryPreview: string | null = null;
	let libraryArtwork: { source: string; fitted: Promise<string | undefined> } | undefined;
	let libraryScale = 100;
	let fitError = false;
	let libraryIconName: string | undefined;
	let libraryColourEdit: { colour: string | null } | undefined;
	let libraryColourButton: HTMLButtonElement | undefined;
	let libraryCanvas: HTMLCanvasElement;
	let libraryTrigger: HTMLButtonElement;
	let pendingEdit: Promise<unknown> = Promise.resolve();
	let savingAppearance: Promise<unknown> | undefined;

	let fonts: string[] = [];
	let dialog: HTMLDialogElement;
	onMount(() => {
		const editor = dialog;
		editor.addEventListener("keydown", handleEditorKeydown);
		editor.showModal();
		return () => {
			editor.removeEventListener("keydown", handleEditorKeydown);
			editor.close();
		};
	});
	onMount(async () => {
		fonts = await invoke("get_fonts");
	});
	onDestroy(() => {
		if (frame) cancelAnimationFrame(frame);
	});

	let fileInput: HTMLInputElement;
	let solidColourInput: HTMLInputElement;
	let canvas: HTMLCanvasElement;

	$: current = instance.states[state];
	$: bold = current.style.includes("Bold");
	$: italic = current.style.includes("Italic");
	$: libraryColour = libraryColourEdit ? libraryColourEdit.colour : (current.icon_colour ?? defaultIconColour);
	$: preview = {
		...current,
		image_override: libraryOpen && libraryPreview ? libraryPreview : current.image_override,
		image_scale: libraryOpen && libraryPreview ? libraryScale : current.image_scale,
		icon_colour: picker === "icon" ? draft : libraryOpen && libraryPreview ? libraryColour : current.icon_colour,
		background_colour: picker === "background" ? (draft ?? "transparent") : current.background_colour,
		colour: picker === "text" ? (draft ?? current.colour) : current.colour,
		stroke_colour: picker === "stroke" ? (draft ?? current.stroke_colour) : current.stroke_colour,
	};
	$: queuePreview(libraryOpen && !picker ? libraryCanvas : canvas, preview, instance.action.states[state]?.image ?? instance.action.icon);

	function queuePreview(canvas: HTMLCanvasElement, appearance: ActionState, fallback: string) {
		if (!canvas) return;
		cancelAnimationFrame(frame);
		frame = requestAnimationFrame(() => {
			void renderImage(canvas, null, appearance, fallback, false, false, true, false, false, 0);
		});
	}

	function openColour(target: ColourTarget) {
		if (picker === target) {
			closeColour();
			return;
		}
		initialColour = target === "icon" && libraryOpen ? libraryColour : (current[colourFields[target]] ?? null);
		if (initialColour === "transparent") initialColour = null;
		if (target === "icon") initialColour ??= defaultIconColour;
		draft = initialColour;
		colourError = "";
		picker = target;
	}

	function closeColour(restoreFocus = true) {
		const target = picker;
		picker = null;
		if (restoreFocus && target) void tick().then(() => (libraryOpen ? libraryColourButton : colourButtons[target])?.focus());
	}

	async function applyColour(colour: string | null) {
		const target = picker;
		if (!target || pending) return;
		if (libraryOpen) {
			libraryColourEdit = { colour };
			closeColour();
			return;
		}
		const context = instance.context;
		const index = state;
		pending = true;
		colourError = "";
		try {
			const save = pendingEdit.then(() => invoke<ActionState>("set_action_colour", { context, index, target, colour }));
			savingAppearance = save;
			const saved = await save;
			if (instance.context === context && instance.states[index]) {
				const field = colourFields[target];
				instance.states[index] = { ...instance.states[index], [field]: saved[field] };
			}
			closeColour();
		} catch (error) {
			console.error(error);
			colourError = $t("colour_picker.error");
		} finally {
			pending = false;
			savingAppearance = undefined;
		}
	}

	function openLibrary() {
		if (libraryOpen) return;
		closeColour(false);
		libraryScale = Math.min(200, Math.max(10, current.image_scale || 100));
		libraryOpen = true;
	}

	function closeLibrary(restoreFocus = true) {
		libraryOpen = false;
		libraryBusy = false;
		libraryPreview = null;
		libraryArtwork = undefined;
		libraryIconName = undefined;
		libraryColourEdit = undefined;
		if (restoreFocus) void tick().then(() => appearanceTab?.focus());
	}

	function artworkForLibrary(source: string) {
		if (libraryArtwork?.source === source) return libraryArtwork;
		libraryArtwork = { source, fitted: fitIconImage(source).catch(() => undefined) };
		return libraryArtwork;
	}

	async function previewLibraryIcon(source: string | null, name?: string) {
		libraryIconName = name;
		if (!source) {
			libraryArtwork = undefined;
			libraryPreview = null;
			return;
		}
		const artwork = artworkForLibrary(source);
		libraryPreview = source;
		const fitted = await artwork.fitted;
		if (libraryArtwork === artwork && fitted) libraryPreview = fitted;
	}

	async function applyLibraryIcon(source: string) {
		const index = state;
		const context = instance.context;
		pending = true;
		const iconColour = libraryColourEdit ?? (current.icon_colour ? undefined : { colour: libraryColour });
		const imageScale = libraryScale;
		const save = pendingEdit.then(async () => {
			const image = await artworkForLibrary(source).fitted;
			if (!image) throw Error("Could not render SVG");
			await invoke("set_library_icon", { context, index, image, iconColour, imageScale });
			return image;
		});
		savingAppearance = save;
		try {
			const image = await save;
			if (context === instance.context && instance.states[index]) {
				instance.states[index] = {
					...instance.states[index],
					image_override: image,
					image_scale: imageScale,
					...(iconColour && { icon_colour: iconColour.colour }),
				};
			}
			closeLibrary();
		} finally {
			pending = false;
			savingAppearance = undefined;
		}
	}

	async function fitCurrentImage() {
		if (pending) return;
		const context = instance.context;
		const index = state;
		const fallback = instance.action.states[index]?.image ?? instance.action.icon;
		const source = getImage(current.image_override ?? current.image, fallback);
		fitError = false;
		pending = true;
		const save = pendingEdit.then(async () => {
			const image = await fitIconImage(source);
			if (!image) throw Error("No visible artwork");
			await invoke("set_library_icon", { context, index, image, imageScale: 100 });
			return image;
		});
		savingAppearance = save;
		try {
			const image = await save;
			if (context === instance.context && instance.states[index]) {
				instance.states[index] = { ...instance.states[index], image_override: image, image_scale: 100 };
			}
		} catch {
			fitError = true;
		} finally {
			pending = false;
			savingAppearance = undefined;
		}
	}

	function updateState(changes: Partial<ActionState>, index = state) {
		const next = { ...instance.states[index], ...changes };
		instance.states[index] = next;
		const context = instance.context;
		pendingEdit = pendingEdit.then(() => invoke("set_state", { context, index, state: next })).catch(console.error);
	}

	function adjustImageScale(delta: number) {
		const next = (current.image_scale || 100) + delta;
		updateState({ image_scale: Math.max(10, Math.min(200, next)) });
	}

	function importImage(file: File) {
		const index = state;
		const context = instance.context;
		const reader = new FileReader();
		reader.onload = async () => {
			const source = reader.result;
			if (typeof source !== "string") return;
			const resized = await resizeImage(source);
			await savingAppearance?.catch(() => {});
			if (instance.context === context && instance.states[index]) updateState({ image_override: resized ?? source }, index);
		};
		reader.readAsDataURL(file);
	}

	function handleDrop(event: DragEvent) {
		event.preventDefault();
		const file = event.dataTransfer?.files?.[0];
		if (file?.type.startsWith("image/")) importImage(file);
	}

	function updateStyle(bold: boolean, italic: boolean) {
		const style = bold && italic ? "Bold Italic" : bold ? "Bold" : italic ? "Italic" : "Regular";
		updateState({ style });
	}

	function updateAlignment(input: HTMLSelectElement) {
		updateState({ alignment: input.value as ActionState["alignment"] });
	}

	function updateNumber(field: "size" | "stroke_size", input: HTMLInputElement) {
		if (input.validity.valid && Number.isInteger(input.valueAsNumber)) updateState({ [field]: input.valueAsNumber });
	}

	function dismissEditor(event: Event) {
		event.preventDefault();
		if (pending || libraryBusy) return;
		if (picker) closeColour();
		else if (libraryOpen) closeLibrary();
		else showEditor = false;
	}

	function handleEditorKeydown(event: KeyboardEvent) {
		if (event.key === "Escape" && !event.defaultPrevented) dismissEditor(event);
	}
</script>

<dialog
	bind:this={dialog}
	on:cancel={dismissEditor}
	aria-label={instance.action.name}
	class="editor-shell fixed inset-0 m-auto p-2 text-neutral-300 bg-neutral-700 border border-neutral-600 rounded-lg w-fit h-fit max-w-[calc(100%-1.25rem)] max-h-[calc(100%-2rem)] overflow-auto"
	class:wide={libraryOpen && !picker}
	class:colour-mode={picker !== null}
	style="color-scheme: dark"
>
	{#if !picker}
		<header class="editor-header">
			<div
				class="editor-tabs"
				role="tablist"
				tabindex="-1"
				aria-label={$t("icon_library.editor_tabs")}
				on:keydown={(event) => {
					if (!["ArrowLeft", "ArrowRight", "Home", "End"].includes(event.key) || pending || libraryBusy) return;
					event.preventDefault();
					if (event.key === "Home" || (event.key !== "End" && libraryOpen)) closeLibrary();
					else {
						openLibrary();
						libraryTrigger?.focus();
					}
				}}
			>
				<button
					type="button"
					role="tab"
					id={"appearance-" + instance.context}
					aria-selected={!libraryOpen}
					aria-controls={"panel-" + instance.context}
					tabindex={libraryOpen ? -1 : 0}
					disabled={pending || libraryBusy}
					bind:this={appearanceTab}
					on:click={() => closeLibrary(false)}>{$t("icon_library.appearance")}</button
				>
				<button
					type="button"
					role="tab"
					id={"library-" + instance.context}
					aria-selected={libraryOpen}
					aria-controls={"panel-" + instance.context}
					tabindex={libraryOpen ? 0 : -1}
					bind:this={libraryTrigger}
					on:click={openLibrary}>{$t("icon_library.title")}</button
				>
			</div>
			<button class="editor-close" type="button" disabled={pending || libraryBusy} aria-label={$t("settings.close")} on:click={() => (showEditor = false)}
				><X size={18} /></button
			>
		</header>
	{/if}
	<div
		id={"panel-" + instance.context}
		role={picker ? undefined : "tabpanel"}
		aria-labelledby={picker ? undefined : (libraryOpen ? "library-" : "appearance-") + instance.context}
	>
		{#if libraryOpen}
			<div hidden={picker !== null}>
				<IconLibrary
					bind:busy={libraryBusy}
					bind:collectionId={libraryCollection}
					bind:colourButton={libraryColourButton}
					iconColour={libraryColour}
					backgroundColour={current.background_colour}
					onPickColour={() => openColour("icon")}
					bind:imageScale={libraryScale}
					onPreview={previewLibraryIcon}
					onApply={applyLibraryIcon}
				>
					<canvas
						slot="preview"
						bind:this={libraryCanvas}
						class="library-canvas"
						class:transparent={current.background_colour === "transparent"}
						width={144}
						height={144}
						aria-label={$t("icon_library.preview")}
					/>
				</IconLibrary>
			</div>
		{/if}
		{#if picker}
			{#key picker}
				<ActionColorPicker
					id={"colour-" + instance.context}
					value={initialColour}
					title={$t("colour_picker.title." + picker)}
					subtitle={libraryIconName ?? instance.action.name}
					resetLabel={picker === "icon" ? $t("colour_picker.original") : picker === "background" ? $t("colour_picker.transparent") : undefined}
					allowOpacity={picker === "background"}
					{pending}
					error={colourError}
					onPreview={(next) => (draft = next)}
					onApply={applyColour}
					onCancel={() => closeColour()}
					applyLabel={libraryOpen ? $t("colour_picker.use_colour") : undefined}
				>
					<canvas slot="preview" bind:this={canvas} class="colour-canvas" width={144} height={144} aria-label={$t("colour_picker.preview")} />
				</ActionColorPicker>
			{/key}
		{:else if !libraryOpen}
			<div class="flex flex-row">
				<div class="select-wrapper m-1 w-full">
					<select
						class="w-full bg-neutral-600! border-neutral-500!"
						bind:value={state}
						on:change={() => {
							closeColour(false);
							closeLibrary(false);
							fitError = false;
						}}
						disabled={pending}
						aria-label={$t("instance_editor.state")}
					>
						{#each instance.states as _, i}
							<option value={i}>{$t("instance_editor.state.n", { n: i + 1 })}</option>
						{/each}
					</select>
				</div>
			</div>
			<fieldset class="flex flex-row mx-1 min-w-0" disabled={pending}>
				<div class="flex flex-col justify-center items-center mt-2 mb-1">
					<button
						on:click={(event) => {
							if (event.ctrlKey) return;
							fileInput.click();
						}}
						on:dragover={(event) => {
							event.preventDefault();
							if (event.dataTransfer) event.dataTransfer.dropEffect = "copy";
						}}
						on:drop={handleDrop}
						on:contextmenu={(event) => {
							event.preventDefault();
							if (current.image_override) updateState({ image_override: null });
							// Support further resetting the base image to the manifest value as a migration path
							// for profiles where the base image and user override image were indistinguishable.
							else updateState({ image: instance.action.states[state]?.image ?? instance.action.icon });
						}}
						title={$t("instance_editor.image.hint")}
						aria-label={$t("instance_editor.image.hint")}
					>
						<canvas
							bind:this={canvas}
							class="bg-black border border-neutral-600 rounded-xl cursor-pointer"
							width={144}
							height={144}
							style={`transform: scale(${128 / 144}); margin: ${(128 - 144) / 2}px;`}
							aria-label={$t("instance_editor.image.n", { n: state + 1 })}
						/>
					</button>
					<div class="flex flex-row items-center justify-center mt-1 space-x-1 text-neutral-300">
						<button
							on:click={() => adjustImageScale(-10)}
							class="w-6 h-6 text-sm bg-neutral-600 hover:bg-neutral-500 transition-colors border border-neutral-500 rounded-md"
							title={$t("instance_editor.image.scale.decrease")}
							aria-label={$t("instance_editor.image.scale.decrease")}
						>
							-
						</button>
						<span class="min-w-12 text-center text-xs tabular-nums">
							{instance.states[state].image_scale || 100}%
						</span>
						<button
							on:click={() => adjustImageScale(10)}
							class="w-6 h-6 text-sm bg-neutral-600 hover:bg-neutral-500 transition-colors border border-neutral-500 rounded-md"
							title={$t("instance_editor.image.scale.increase")}
							aria-label={$t("instance_editor.image.scale.increase")}
						>
							+
						</button>
					</div>
					<button
						type="button"
						class="mt-1.5 rounded-md border border-neutral-500 px-1.5 py-0.5 text-xs text-neutral-100 hover:bg-neutral-600"
						on:click={fitCurrentImage}>{$t("instance_editor.image.fit")}</button
					>
					{#if fitError}<p class="mt-1 max-w-32 text-xs text-red-300" role="alert">{$t("instance_editor.image.fit_error")}</p>{/if}

					<div class="mt-2 flex items-center gap-1">
						{#each targets as target}
							{@const colour = target === "icon" ? (current.icon_colour ?? defaultIconColour) : current.background_colour}
							<button
								type="button"
								class="flex items-center gap-1 rounded-md border border-neutral-500 px-1.5 py-0.5 text-xs text-neutral-100 hover:bg-neutral-600"
								aria-expanded={picker === target}
								bind:this={colourButtons[target]}
								on:click={() => openColour(target)}
							>
								<span
									class="colour-chip size-3 rounded-sm border border-neutral-400"
									class:transparent={!colour || colour === "transparent"}
									style:background-color={colour ?? "transparent"}
									aria-hidden="true"
								></span>
								{$t("colour_picker." + target)}
							</button>
						{/each}
					</div>
					<button
						on:click={() => solidColourInput.click()}
						on:focus={() => {
							if (navigator.userAgent.toLowerCase().includes("mac")) solidColourInput.className = "";
						}}
						on:mouseover={() => {
							if (navigator.userAgent.toLowerCase().includes("mac")) solidColourInput.className = "";
						}}
						on:blur={() => {
							if (navigator.userAgent.toLowerCase().includes("mac")) solidColourInput.className = "absolute invisible w-0 h-0";
						}}
						on:mouseleave={() => {
							if (navigator.userAgent.toLowerCase().includes("mac")) solidColourInput.className = "absolute invisible w-0 h-0";
						}}
						class="mt-1 px-0.5 text-sm text-neutral-300 bg-neutral-600 hover:bg-neutral-500 transition-colors border border-neutral-500 rounded-lg"
					>
						{$t("instance_editor.solid_colour")}
						<input
							bind:this={solidColourInput}
							type="color"
							class="absolute invisible w-0 h-0"
							value="#FFFFFE"
							on:change={() => {
								const canvas = document.createElement("canvas");
								canvas.width = 1;
								canvas.height = 1;
								const context = canvas.getContext("2d");
								if (!context) return;
								context.fillStyle = solidColourInput.value;
								context.fillRect(0, 0, canvas.width, canvas.height);
								updateState({ image_override: canvas.toDataURL("image/png"), icon_colour: null });
							}}
						/>
					</button>
				</div>
				<input
					bind:this={fileInput}
					type="file"
					class="hidden"
					accept="image/*"
					on:change={() => {
						const file = fileInput.files?.[0];
						if (file) importImage(file);
						fileInput.value = "";
					}}
				/>

				<div class="flex flex-col justify-center pl-4 pr-2 pt-4 pb-2 space-y-2">
					<div class="flex flex-row items-center space-x-2">
						<label for="editor-text">{$t("instance_editor.text")}</label>
						<textarea
							value={current.text_override ?? ""}
							on:input={(event) => updateState({ text_override: event.currentTarget.value })}
							placeholder={instance.states[state].text}
							rows="1"
							class="w-full px-1 text-neutral-300 bg-neutral-600 border border-neutral-500 rounded-lg resize-none"
							id="editor-text"
						/>
					</div>
					<div class="flex flex-row items-center">
						<label for="editor-colour" class="mr-2">{$t("instance_editor.colour")}</label>
						<button
							type="button"
							id="editor-colour"
							class="text-colour-control"
							aria-label={$t("colour_picker.title.text")}
							aria-expanded={picker === "text"}
							bind:this={colourButtons.text}
							on:click={() => openColour("text")}
						>
							<span style:background-color={current.colour} aria-hidden="true"></span>
						</button>
						<label for="editor-show" class="mr-2">{$t("instance_editor.show")}</label>
						<input
							type="checkbox"
							checked={current.show}
							on:change={(event) => updateState({ show: event.currentTarget.checked })}
							class="mr-4 mt-1 scale-125"
							id="editor-show"
						/>
						<div class="select-wrapper">
							<select
								value={current.alignment}
								on:change={(event) => updateAlignment(event.currentTarget)}
								class="bg-neutral-600! border-neutral-500! py-0.5! pr-8!"
								aria-label={$t("instance_editor.alignment")}
							>
								<option value="top">{$t("instance_editor.alignment.top")}</option>
								<option value="middle">{$t("instance_editor.alignment.middle")}</option>
								<option value="bottom">{$t("instance_editor.alignment.bottom")}</option>
							</select>
						</div>
					</div>
					<div class="flex flex-row items-center">
						<label for="editor-stroke" class="mr-2">{$t("instance_editor.stroke")}</label>
						<button
							type="button"
							id="editor-stroke"
							class="text-colour-control"
							aria-label={$t("colour_picker.title.stroke")}
							aria-expanded={picker === "stroke"}
							bind:this={colourButtons.stroke}
							on:click={() => openColour("stroke")}
						>
							<span style:background-color={current.stroke_colour} aria-hidden="true"></span>
						</button>
						<label for="editor-outline" class="mr-2">{$t("instance_editor.outline")}</label>
						<input
							type="number"
							min="0"
							max="65535"
							value={current.stroke_size}
							on:input={(event) => updateNumber("stroke_size", event.currentTarget)}
							class="px-0.5 w-14 text-neutral-300 bg-neutral-600 border border-neutral-500 rounded-lg"
							id="editor-outline"
						/>
					</div>
					<div class="flex flex-row items-center">
						<label for="editor-font" class="mr-2">{$t("instance_editor.font")}</label>
						<input
							list="families"
							value={current.family}
							on:input={(event) => updateState({ family: event.currentTarget.value })}
							placeholder={$t("instance_editor.font.placeholder")}
							class="w-full px-1 text-neutral-300 bg-neutral-600 border border-neutral-500 rounded-lg"
							id="editor-font"
						/>
						<datalist id="families">
							<option value="Liberation Sans">Liberation Sans</option>
							<option value="Archivo Black">Archivo Black</option>
							<option value="Comic Neue">Comic Neue</option>
							<option value="Courier Prime">Courier Prime</option>
							<option value="Tinos">Tinos</option>
							<option value="Anton">Anton</option>
							<option value="Liberation Serif">Liberation Serif</option>
							<option value="Open Sans">Open Sans</option>
							<option value="Fira Sans">Fira Sans</option>
							<option disabled>──────────</option>
							{#each fonts as font}
								<option value={font}>{font}</option>
							{/each}
						</datalist>
					</div>
					<div class="flex flex-row items-center">
						<label for="editor-bold" class="mr-3 font-bold">B</label>
						<input
							type="checkbox"
							checked={bold}
							on:change={(event) => updateStyle(event.currentTarget.checked, italic)}
							class="mr-4 mt-1 scale-125"
							id="editor-bold"
						/>
						<label for="editor-italic" class="mr-3 italic">I</label>
						<input
							type="checkbox"
							checked={italic}
							on:change={(event) => updateStyle(bold, event.currentTarget.checked)}
							class="mr-4 mt-1 scale-125"
							id="editor-italic"
						/>
						<label for="editor-underline" class="mr-3 underline">U</label>
						<input
							type="checkbox"
							checked={current.underline}
							on:change={(event) => updateState({ underline: event.currentTarget.checked })}
							class="mr-4 mt-1 scale-125"
							id="editor-underline"
						/>
						<label for="editor-size" class="mr-2">{$t("instance_editor.font.size")}</label>
						<input
							type="number"
							min="0"
							max="65535"
							value={current.size}
							on:input={(event) => updateNumber("size", event.currentTarget)}
							class="px-0.5 w-14 text-neutral-300 bg-neutral-600 border border-neutral-500 rounded-lg"
							id="editor-size"
						/>
					</div>
				</div>
			</fieldset>
		{/if}
	</div>
</dialog>

<style>
	.editor-shell::backdrop {
		background: transparent;
	}
	.editor-shell.colour-mode {
		width: min(38.75rem, calc(100vw - 1.25rem));
		padding: 0;
		background: #343434;
		border-radius: 1rem;
		box-shadow: 0 12px 35px #0007;
	}
	.colour-canvas {
		width: 3.375rem;
		height: 3.375rem;
		flex: none;
		border: 1px solid #737373;
		border-radius: 0.5rem;
		background: #000;
	}

	.editor-shell.wide {
		width: min(57rem, calc(100vw - 1.25rem));
		padding: 0;
		background: #343434;
		box-shadow: 0 12px 35px #0007;
	}
	.editor-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
		padding: 0 0.25rem;
		border-bottom: 1px solid #5b5b5b;
	}
	.wide .editor-header {
		padding: 0.25rem 0.75rem 0;
		background: #2c2c2c;
	}
	.editor-tabs {
		display: flex;
		gap: 0.25rem;
		min-width: 0;
	}
	.editor-tabs button {
		padding: 0.5rem 0.65rem;
		font-size: 0.8125rem;
		font-weight: 600;
		border-bottom: 2px solid transparent;
	}
	.editor-tabs button[aria-selected="true"] {
		color: #fff;
		border-bottom-color: #9ec5ff;
	}
	.editor-tabs button:hover,
	.editor-close:hover {
		color: #fff;
		background: #4a4a4a;
	}
	.editor-close {
		display: grid;
		place-items: center;
		width: 1.875rem;
		height: 1.875rem;
		border-radius: 0.4rem;
	}
	.editor-close:disabled {
		opacity: 0.5;
		cursor: default;
	}
	.library-canvas {
		width: 100%;
		height: auto;
		background: #141414;
		border: 1px solid #5b5b5b;
		border-radius: 0.65rem;
	}

	.library-canvas.transparent {
		background: repeating-conic-gradient(#909090 0% 25%, #737373 0% 50%) 0 0 / 0.5rem 0.5rem;
	}

	.text-colour-control {
		display: grid;
		place-items: center;
		width: 2rem;
		height: 1.35rem;
		margin-right: 0.5rem;
		padding: 0.2rem;
		border: 1px solid #737373;
		border-radius: 0.4rem;
		background: #454545;
	}
	.text-colour-control:hover {
		background: #595959;
	}
	.text-colour-control > span {
		width: 100%;
		height: 100%;
		border: 1px solid #ffffff30;
		border-radius: 0.2rem;
	}

	.colour-chip.transparent {
		background: repeating-conic-gradient(#737373 0% 25%, #404040 0% 50%) 0 0 / 6px 6px;
	}
</style>
