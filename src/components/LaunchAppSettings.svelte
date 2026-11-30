<script lang="ts">
	import type { ActionInstance } from "$lib/ActionInstance";
	import { t } from "$lib/i18n";
	import { invoke } from "@tauri-apps/api/core";
	import { onMount } from "svelte";

	export let instance: ActionInstance;
	type LauncherOption = "close_app_on_hold" | "show_app_running";
	export let onSettings: (option: LauncherOption, enabled: boolean) => void;

	const options = [
		{ field: "close_app_on_hold", label: "launch_app.close_on_hold", command: "set_close_app_on_hold" },
		{ field: "show_app_running", label: "launch_app.show_running", command: "set_show_app_running" },
	] as const;

	let available: boolean | undefined;
	let saving = false;
	let failed = false;

	async function checkAvailability() {
		available = await invoke<boolean>("can_close_app_windows").catch(() => false);
	}

	onMount(() => {
		void checkAvailability();
	});

	async function toggle(option: (typeof options)[number]) {
		if (saving) return;
		const enabled = instance[option.field] !== true;
		saving = true;
		failed = false;
		try {
			await invoke(option.command, { context: instance.context, enabled });
			onSettings(option.field, enabled);
		} catch (error) {
			console.error("Failed to save app launcher setting", error);
			failed = true;
		} finally {
			saving = false;
		}
	}
</script>

<svelte:window on:focus={checkAvailability} />

<div class="shrink-0 px-3 pb-2.5">
	<div class="rounded-lg border border-neutral-600 bg-neutral-700/60">
		{#each options as option (option.field)}
			{@const showRequirement = option.field === "close_app_on_hold" && available === false}
			{@const enabled = instance[option.field] === true}
			<div class="border-neutral-600 [&+div]:border-t">
				<button
					type="button"
					role="switch"
					aria-checked={enabled}
					aria-labelledby={`${option.field}-label`}
					aria-describedby={`${option.field}-description${showRequirement ? " launch-hold-requirement" : ""}`}
					aria-disabled={saving}
					class="flex w-full items-center justify-between gap-4 rounded-lg px-3 py-2 text-left transition-colors hover:bg-neutral-700 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-blue-400 aria-disabled:cursor-wait motion-reduce:transition-none"
					on:click={() => toggle(option)}
				>
					<span class="min-w-0">
						<span id={`${option.field}-label`} class="block text-sm font-medium text-neutral-100">{$t(option.label)}</span>
						<span id={`${option.field}-description`} class="mt-0.5 block text-xs leading-4 text-neutral-300">{$t(`${option.label}.description`)}</span>
					</span>
					<span
						aria-hidden="true"
						class="flex h-5 w-9 shrink-0 items-center rounded-full p-0.5 transition-colors motion-reduce:transition-none {enabled
							? 'bg-blue-600'
							: 'bg-neutral-800 ring-1 ring-inset ring-neutral-500'}"
					>
						<span class="h-4 w-4 rounded-full bg-neutral-100 shadow-sm transition-transform motion-reduce:transition-none" class:translate-x-4={enabled}></span>
					</span>
				</button>
				{#if showRequirement}
					<p id="launch-hold-requirement" class="border-t border-neutral-600 px-3 py-2 text-xs leading-4 text-neutral-300">
						{$t("launch_app.close_on_hold.requirement")}
					</p>
				{/if}
			</div>
		{/each}
	</div>
	{#if failed}
		<p class="px-1 pt-2 text-xs text-red-300" role="alert">{$t("launch_app.close_on_hold.error")}</p>
	{/if}
</div>
