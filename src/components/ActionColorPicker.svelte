<script lang="ts">
	import { hexToHls, hlsToHex, normalizeHex, palette, type HLS } from "$lib/actionColours";
	import { t } from "$lib/i18n";
	import X from "phosphor-svelte/lib/X";
	import { onMount, tick } from "svelte";

	export let value: string | null;
	export let title: string;
	export let subtitle: string;
	export let id: string;
	export let resetLabel: string | undefined = undefined;
	export let allowOpacity = false;
	export let applyLabel: string | undefined = undefined;
	export let pending = false;
	export let error = "";
	export let onPreview: (value: string | null) => void;
	export let onApply: (value: string | null) => void;
	export let onCancel: () => void;

	const modes = ["palette", "hex", "hls"] as const;
	type Mode = (typeof modes)[number];
	let view: Mode = "palette";
	const modeButtons: Partial<Record<Mode, HTMLButtonElement>> = {};

	const rgba = allowOpacity && value?.match(/^(#[0-9a-f]{6})([0-9a-f]{2})$/i);
	const initial = rgba ? normalizeHex(rgba[1]) : value && normalizeHex(value);
	let rgb = initial || "#4C6EF5";
	let opacity = rgba ? (parseInt(rgba[2], 16) * 100) / 255 : initial ? 100 : 18;
	let hex = rgb.slice(1);
	let hls = hexToHls(rgb);
	let familyIndex = familyOf(rgb);
	let invalid = false;

	const presets = [
		{ name: "soft", value: 10 },
		{ name: "medium", value: 20 },
		{ name: "strong", value: 40 },
		{ name: "solid", value: 85 },
	] as const;
	const channels = [
		{ key: "hue", max: 360, unit: "°" },
		{ key: "lightness", max: 100, unit: "%" },
		{ key: "saturation", max: 100, unit: "%" },
	] as const;

	$: tracks = {
		hue: "linear-gradient(90deg,#f00,#ff0,#0f0,#0ff,#00f,#f0f,#f00)",
		lightness: `linear-gradient(90deg,#000,${hlsToHex({ ...hls, lightness: 50 })},#fff)`,
		saturation: `linear-gradient(90deg,${hlsToHex({ ...hls, saturation: 0 })},${hlsToHex({ ...hls, saturation: 100 })})`,
	};
	$: colour = encodeColour(rgb, allowOpacity ? opacity : 100);
	$: onPreview(colour);

	onMount(() => modeButtons.palette?.focus());

	function familyOf(colour: string) {
		const index = palette.findIndex((family) => family.shades.includes(colour));
		return index === -1 ? palette.findIndex((family) => family.key === "indigo") : index;
	}

	function encodeColour(colour: string, opacity: number) {
		const alpha = Math.round((opacity * 255) / 100);
		if (alpha === 0) return null;
		return alpha === 255 ? colour : colour + alpha.toString(16).toUpperCase().padStart(2, "0");
	}

	function selectColour(next: string) {
		rgb = next;
		hls = hexToHls(rgb, hls.hue);
		familyIndex = familyOf(rgb);
		hex = rgb.slice(1);
		invalid = false;
	}

	function editHex(input: string) {
		hex = input.toUpperCase();
		const parsed = normalizeHex(hex);
		invalid = parsed === null;
		if (!parsed) return;
		rgb = parsed;
		hls = hexToHls(rgb, hls.hue);
		familyIndex = familyOf(rgb);
	}

	function editHls(channel: keyof HLS, value: number) {
		hls = { ...hls, [channel]: value };
		rgb = hlsToHex(hls);
		hex = rgb.slice(1);
		familyIndex = familyOf(rgb);
		invalid = false;
	}

	function changeMode(mode: Mode) {
		if (invalid) {
			hex = rgb.slice(1);
			invalid = false;
		}
		view = mode;
	}

	function handleTabs(event: KeyboardEvent) {
		const index = modes.indexOf(view);
		const next =
			event.key === "Home"
				? 0
				: event.key === "End"
					? modes.length - 1
					: event.key === "ArrowLeft"
						? (index + modes.length - 1) % modes.length
						: event.key === "ArrowRight"
							? (index + 1) % modes.length
							: null;
		if (next === null || pending) return;
		event.preventDefault();
		const mode = modes[next];
		changeMode(mode);
		void tick().then(() => modeButtons[mode]?.focus());
	}
</script>

<section class="picker" aria-labelledby={id + "-title"} aria-busy={pending}>
	<header class="picker-header">
		<div class="min-w-0">
			<h2 id={id + "-title"}>{title}</h2>
			<p class="subtitle" title={subtitle}>{subtitle}</p>
		</div>
		<button type="button" class="close" aria-label={$t("settings.close")} disabled={pending} on:click={onCancel}><X size={18} /></button>
	</header>

	<div class="picker-body">
		<div class="mode-tabs" role="tablist" tabindex="-1" aria-label={$t("colour_picker.mode")} on:keydown={handleTabs}>
			{#each modes as mode}
				<button
					bind:this={modeButtons[mode]}
					id={id + "-" + mode}
					type="button"
					role="tab"
					aria-selected={mode === view}
					aria-controls={id + "-panel"}
					tabindex={mode === view ? 0 : -1}
					disabled={pending}
					on:click={() => changeMode(mode)}
				>
					{#if mode === "palette"}<span class="rainbow" aria-hidden="true"></span>{/if}
					{$t("colour_picker." + mode)}
				</button>
			{/each}
		</div>

		<div id={id + "-panel"} role="tabpanel" aria-labelledby={id + "-" + view}>
			{#if view === "palette"}
				<div class="families" role="group" aria-label={$t("colour_picker.families")}>
					{#each palette as family, index (family.key)}
						{@const representative = family.shades[6] ?? family.shades[0]}
						<button class="family" type="button" aria-pressed={familyIndex === index} disabled={pending} on:click={() => selectColour(representative)}>
							<span class="dot" class:basic-dot={family.key === "basic"} style:background-color={representative} aria-hidden="true"></span>
							{$t("colour_picker.family." + family.key)}
						</button>
					{/each}
				</div>
				{@const family = palette[familyIndex]}
				<div class="colour-panel shades-panel">
					<div class="panel-heading">
						<h3>
							{family.key === "basic"
								? $t("colour_picker.family.basic")
								: $t("colour_picker.family_shades", { name: $t("colour_picker.family." + family.key) })}
						</h3>
						<code>{rgb}</code>
					</div>
					<div class="shades" class:basic-shades={family.key === "basic"} role="group" aria-label={$t("colour_picker.shades")}>
						{#each family.shades as shade (shade)}
							{@const label = family.key === "basic" ? $t(shade === "#FFFFFF" ? "colour_picker.white" : "colour_picker.black") : shade}
							<button
								class="shade"
								type="button"
								style:background-color={shade}
								aria-label={label}
								aria-pressed={rgb === shade}
								title={label}
								disabled={pending}
								on:click={() => selectColour(shade)}
							></button>
						{/each}
					</div>
				</div>
			{:else if view === "hex"}
				<div class="colour-panel hex-panel">
					<span class="hex-swatch" style:background-color={rgb} aria-hidden="true"></span>
					<label class="hex-label">
						<span>{$t("colour_picker.hex_code")}</span>
						<span class="hex-field">
							<span aria-hidden="true">#</span>
							<input
								type="text"
								maxlength="7"
								spellcheck="false"
								autocomplete="off"
								aria-invalid={invalid}
								aria-describedby={invalid ? id + "-hex-error" : undefined}
								value={hex}
								disabled={pending}
								on:input={(event) => editHex(event.currentTarget.value.replace(/^#/, ""))}
								on:blur={() => {
									if (!invalid) hex = rgb.slice(1);
								}}
							/>
						</span>
						{#if invalid}<span id={id + "-hex-error"} class="picker-error">{$t("colour_picker.invalid_hex")}</span>{/if}
					</label>
				</div>
			{:else}
				<div class="colour-panel hls-panel">
					{#each channels as channel (channel.key)}
						<label class="range-label">
							<span class="panel-heading">
								<span>{$t("colour_picker." + channel.key)}</span>
								<span class="number" aria-hidden="true">{Math.round(hls[channel.key])}{channel.unit}</span>
							</span>
							<input
								type="range"
								min="0"
								max={channel.max}
								value={hls[channel.key]}
								disabled={pending}
								aria-valuetext={Math.round(hls[channel.key]) + channel.unit}
								style:--colour-track={tracks[channel.key]}
								on:input={(event) => editHls(channel.key, event.currentTarget.valueAsNumber)}
							/>
						</label>
					{/each}
				</div>
			{/if}
		</div>

		{#if allowOpacity}
			<div class="opacity">
				<label class="range-label">
					<span class="panel-heading">
						<span>{$t("colour_picker.opacity")}</span>
						<span class="number accent" aria-hidden="true">{Math.round(opacity)}%</span>
					</span>
					<input
						type="range"
						min="0"
						max="100"
						value={opacity}
						disabled={pending}
						aria-valuetext={Math.round(opacity) + "%"}
						style:--colour-track={`linear-gradient(90deg, #262626, ${rgb})`}
						on:input={(event) => (opacity = event.currentTarget.valueAsNumber)}
					/>
				</label>
				<div class="presets">
					{#each presets as preset (preset.value)}
						<button type="button" aria-pressed={Math.round(opacity) === preset.value} disabled={pending} on:click={() => (opacity = preset.value)}>
							{$t("colour_picker.preset." + preset.name)} ({preset.value}%)
						</button>
					{/each}
				</div>
			</div>
		{/if}

		<div class="preview-card">
			<slot name="preview" />
			<div class="min-w-0">
				<h3>{$t("colour_picker.preview")}</h3>
				<p class="subtitle" title={subtitle}>{subtitle}</p>
			</div>
		</div>
		{#if error}<p class="picker-error" role="alert">{error}</p>{/if}
	</div>

	<footer class="picker-footer">
		{#if resetLabel}
			<button type="button" disabled={pending} on:click={() => onApply(null)}>{resetLabel}</button>
		{/if}
		<div class="footer-actions">
			<button type="button" disabled={pending} on:click={onCancel}>{$t("colour_picker.cancel")}</button>
			<button type="button" class="primary" disabled={invalid || pending} on:click={() => onApply(colour)}>{applyLabel ?? $t("colour_picker.apply")}</button>
		</div>
	</footer>
</section>

<style>
	.picker {
		color-scheme: dark;
		color: #ededed;
		font-size: 0.875rem;
		padding: 0.75rem 0.875rem;
	}
	.picker-header,
	.panel-heading,
	.picker-footer,
	.footer-actions {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 0.5rem;
	}
	.picker-header {
		border-bottom: 1px solid #525252;
		padding: 0 0 0.625rem;
	}
	h2 {
		font-size: 1rem;
		font-weight: 650;
		color: #fafafa;
	}
	h3 {
		font-weight: 600;
	}
	.subtitle {
		color: #c6c6c6;
		overflow: hidden;
		white-space: nowrap;
		text-overflow: ellipsis;
		font-size: 0.75rem;
	}
	.close {
		display: grid;
		place-items: center;
		border-radius: 0.375rem;
		width: 2rem;
		height: 2rem;
		flex: none;
	}
	.picker-body {
		display: grid;
		gap: 0.75rem;
		padding-block: 0.625rem;
	}
	.mode-tabs {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		background: #252525;
		padding: 0.2rem;
		gap: 0.2rem;
		border-radius: 0.5rem;
	}
	.mode-tabs button {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.375rem;
		border-radius: 0.325rem;
		color: #cdcdcd;
		font-size: 0.8125rem;
		padding: 0.425rem 0.2rem;
	}
	.mode-tabs button[aria-selected="true"] {
		background: #464646;
		color: #fff;
		font-weight: 600;
	}
	.rainbow,
	.dot {
		display: inline-block;
		flex: none;
		width: 0.7rem;
		height: 0.7rem;
		border-radius: 50%;
	}
	.rainbow {
		background: linear-gradient(135deg, #fa5252, #fab005, #12b886, #4c6ef5);
	}
	.families,
	.presets,
	.picker-footer {
		display: flex;
		flex-wrap: wrap;
		gap: 0.375rem;
	}
	.family,
	.presets button,
	.picker-footer button {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 0.375rem;
		border: 1px solid #747474;
		border-radius: 999px;
		padding: 0.25rem 0.625rem;
		font-size: 0.8125rem;
	}
	button[aria-pressed="true"]:not(.shade) {
		border-color: #9ec5ff;
		background: #253c5c;
		color: #fff;
	}
	button:enabled:hover:not(.shade) {
		background: #505050;
	}
	button:disabled {
		opacity: 0.55;
		cursor: default;
	}
	button:focus-visible,
	input:focus-visible {
		outline: 2px solid #a8caff;
		outline-offset: 2px;
	}
	.colour-panel,
	.preview-card {
		background: #292929;
		border: 1px solid #595959;
		border-radius: 0.625rem;
		padding: 0.65rem 0.75rem;
	}
	.shades-panel {
		margin-top: 0.625rem;
	}
	code {
		font-size: 0.75rem;
		border: 1px solid #595959;
		padding: 0.1rem 0.375rem;
		border-radius: 0.3rem;
		background: #343434;
	}
	.shades {
		display: grid;
		grid-template-columns: repeat(10, minmax(0, 1fr));
		gap: 0.25rem;
		margin-top: 0.625rem;
	}
	.basic-dot {
		background-image: linear-gradient(135deg, #fff 50%, #000 50%);
	}
	.basic-shades {
		grid-template-columns: repeat(2, minmax(0, 3.5rem));
	}

	.shade {
		aspect-ratio: 1.4;
		border: 1px solid #0004;
		border-radius: 0.3rem;
	}
	.shade[aria-pressed="true"] {
		box-shadow:
			inset 0 0 0 2px #fff,
			inset 0 0 0 3px #171717;
	}
	.shade:enabled:hover {
		transform: translateY(-2px);
	}
	.hex-panel,
	.preview-card {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}
	.hex-swatch {
		display: block;
		flex: none;
		width: 2.75rem;
		height: 2.75rem;
		border: 2px solid #888;
		border-radius: 0.5rem;
	}
	.hex-label {
		display: grid;
		gap: 0.25rem;
		flex: 1;
		min-width: 0;
		font-size: 0.8125rem;
	}
	.hex-field {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		border: 1px solid #737373;
		border-radius: 0.375rem;
		padding: 0.375rem 0.625rem;
		background: #202020;
		font-family: monospace;
	}
	.hex-field input {
		width: 100%;
		min-width: 0;
	}
	.hex-field:focus-within {
		border-color: #9ec5ff;
	}
	.hls-panel {
		display: grid;
		gap: 0.375rem;
	}
	.range-label {
		display: grid;
		gap: 0.25rem;
	}
	.number {
		font-variant-numeric: tabular-nums;
		font-size: 0.75rem;
	}
	.accent {
		color: #aad0ff;
	}
	input[type="range"] {
		appearance: none;
		width: 100%;
		min-width: 0;
		height: 1.25rem;
		background: transparent;
	}
	input[type="range"]::-webkit-slider-runnable-track {
		height: 0.5rem;
		border-radius: 999px;
		background: var(--colour-track);
		box-shadow: 0 0 0 1px #a3a3a3;
	}
	input[type="range"]::-webkit-slider-thumb {
		appearance: none;
		width: 0.875rem;
		height: 0.875rem;
		margin-top: -0.1875rem;
		border: 2px solid #171717;
		border-radius: 50%;
		background: #fff;
	}
	.presets {
		margin-top: 0.35rem;
	}
	.presets button {
		flex: 1 0 auto;
	}
	.picker-footer {
		padding-top: 0.625rem;
		border-top: 1px solid #525252;
	}
	.footer-actions {
		flex-wrap: wrap;
		margin-left: auto;
	}
	.picker-footer button {
		padding: 0.4rem 0.875rem;
	}
	.picker-footer .primary {
		background: #275ac8;
		border-color: #5c86df;
		color: #fff;
	}
	.picker-footer .primary:enabled:hover {
		background: #386ad5;
	}
	.picker-error {
		color: #fca5a5;
		font-size: 0.8125rem;
	}
</style>
