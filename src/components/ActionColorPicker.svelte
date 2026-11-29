<script lang="ts">
	import { hexToHls, hlsToHex, normalizeHex, palette, type HLS } from "$lib/actionColours";
	import { t } from "$lib/i18n";
	import { onMount } from "svelte";

	export let value: string | null;
	export let title: string;
	export let resetLabel: string;
	export let pending = false;
	export let error = "";
	export let onPreview: (value: string | null) => void;
	export let onApply: (value: string | null) => void;
	export let onCancel: () => void;

	const initial = value === null ? null : normalizeHex(value);
	const defaultHex = initial ?? "#4C6EF5";
	let hex = defaultHex;
	let draft = initial;
	let hls = hexToHls(defaultHex);
	let invalid = false;
	let view: "palette" | "custom" = "palette";
	let familyIndex = Math.max(
		0,
		palette.findIndex((family) => family.shades.includes(defaultHex)),
	);
	if (initial === null) familyIndex = palette.findIndex((family) => family.key === "indigo");
	let firstButton: HTMLButtonElement;

	onMount(() => firstButton?.focus());

	function selectColour(next: string | null) {
		draft = next;
		invalid = false;
		if (next) {
			hex = next;
			hls = hexToHls(next, hls.hue);
		} else {
			hex = hlsToHex(hls);
		}
		onPreview(next);
	}

	function editHex(input: string) {
		hex = input;
		const parsed = normalizeHex(input);
		invalid = !parsed;
		if (parsed) {
			draft = parsed;
			hls = hexToHls(parsed, hls.hue);
			onPreview(parsed);
		}
	}

	function editHls(channel: keyof HLS, input: number) {
		hls = { ...hls, [channel]: input };
		draft = hlsToHex(hls);
		hex = draft;
		invalid = false;
		onPreview(draft);
	}

	$: tracks = {
		hue: "linear-gradient(90deg,#f00,#ff0,#0f0,#0ff,#00f,#f0f,#f00)",
		lightness: `linear-gradient(90deg,#000,${hlsToHex({ ...hls, lightness: 50 })},#fff)`,
		saturation: `linear-gradient(90deg,${hlsToHex({ ...hls, saturation: 0 })},${hlsToHex({ ...hls, saturation: 100 })})`,
	};

	const channels = [
		{ key: "hue", max: 360, unit: "°" },
		{ key: "lightness", max: 100, unit: "%" },
		{ key: "saturation", max: 100, unit: "%" },
	] as const;
</script>

<section class="picker mx-1 mt-3 border-t border-neutral-500 px-2 pb-2 pt-3 text-sm text-neutral-200" aria-label={title}>
	<div class="mb-3 flex flex-wrap items-center justify-between gap-2">
		<h2 class="font-medium">{title}</h2>
		<div class="flex rounded-md border border-neutral-500 bg-neutral-800 p-0.5" role="group" aria-label={$t("colour_picker.mode")}>
			<button
				bind:this={firstButton}
				type="button"
				class="rounded px-2.5 py-1 hover:bg-neutral-600"
				class:bg-neutral-600={view === "palette"}
				aria-pressed={view === "palette"}
				on:click={() => (view = "palette")}>{$t("colour_picker.palette")}</button
			>
			<button
				type="button"
				class="rounded px-2.5 py-1 hover:bg-neutral-600"
				class:bg-neutral-600={view === "custom"}
				aria-pressed={view === "custom"}
				on:click={() => (view = "custom")}>{$t("colour_picker.custom")}</button
			>
		</div>
	</div>

	{#if view === "palette"}
		<div class="flex flex-wrap gap-1.5" role="group" aria-label={$t("colour_picker.families")}>
			{#each palette as family, index (family.key)}
				<button
					type="button"
					class="size-6 rounded border border-black/40"
					class:ring-2={familyIndex === index}
					class:ring-blue-300={familyIndex === index}
					style:background-color={family.shades[6]}
					aria-label={$t("colour_picker.family." + family.key)}
					aria-pressed={familyIndex === index}
					title={$t("colour_picker.family." + family.key)}
					on:click={() => (familyIndex = index)}
				></button>
			{/each}
		</div>
		<div class="mt-2 flex flex-wrap gap-1.5" role="group" aria-label={$t("colour_picker.shades")}>
			{#each palette[familyIndex].shades as shade (shade)}
				<button
					type="button"
					class="size-7 rounded border border-black/40"
					class:ring-2={draft === shade}
					class:ring-blue-300={draft === shade}
					style:background-color={shade}
					aria-label={shade}
					aria-pressed={draft === shade}
					title={shade}
					on:click={() => selectColour(shade)}
				></button>
			{/each}
		</div>
	{:else}
		<div class="grid gap-2">
			{#each channels as channel (channel.key)}
				<label class="grid grid-cols-[7rem_1fr_3rem] items-center gap-2">
					<span>{$t("colour_picker." + channel.key)}</span>
					<input
						type="range"
						min="0"
						max={channel.max}
						value={hls[channel.key]}
						on:input={(event) => editHls(channel.key, event.currentTarget.valueAsNumber)}
						class="colour-range min-w-0"
						style:--colour-track={tracks[channel.key]}
					/>
					<span class="text-right text-neutral-300 tabular-nums" aria-hidden="true">{Math.round(hls[channel.key])}{channel.unit}</span>
				</label>
			{/each}
			<label class="flex items-center gap-2">
				<span>Hex</span>
				<input
					class="w-28 rounded border border-neutral-500 bg-neutral-800 px-2 py-1 text-neutral-100"
					maxlength="7"
					spellcheck="false"
					aria-invalid={invalid}
					aria-describedby={invalid ? "colour-picker-hex-error" : undefined}
					value={hex}
					on:input={(event) => editHex(event.currentTarget.value)}
				/>
				{#if invalid}<span id="colour-picker-hex-error" class="text-red-300">{$t("colour_picker.invalid_hex")}</span>{/if}
			</label>
		</div>
	{/if}

	{#if error}<p class="mt-2 text-red-300" role="alert">{error}</p>{/if}
	<div class="mt-3 flex flex-wrap items-center justify-end gap-2">
		<button type="button" disabled={pending} class="mr-auto rounded px-2 py-1 hover:bg-neutral-600" on:click={() => selectColour(null)}>{resetLabel}</button>
		<button type="button" disabled={pending} class="rounded px-2 py-1 hover:bg-neutral-600" on:click={onCancel}>{$t("colour_picker.cancel")}</button>
		<button
			type="button"
			disabled={invalid || pending}
			class="rounded bg-blue-600 px-3 py-1 font-medium text-white hover:bg-blue-500 disabled:cursor-not-allowed disabled:opacity-50"
			on:click={() => onApply(draft)}>{$t("colour_picker.apply")}</button
		>
	</div>
</section>

<style>
	.picker {
		color-scheme: dark;
	}

	.colour-range {
		appearance: none;
		height: 1.25rem;
		background: transparent;
	}

	.colour-range::-webkit-slider-runnable-track {
		height: 0.5rem;
		border-radius: 9999px;
		background: var(--colour-track);
		box-shadow: 0 0 0 1px #a3a3a3;
	}

	.colour-range::-webkit-slider-thumb {
		appearance: none;
		width: 0.875rem;
		height: 0.875rem;
		margin-top: -0.1875rem;
		border: 2px solid #171717;
		border-radius: 50%;
		background: #fff;
	}
</style>
