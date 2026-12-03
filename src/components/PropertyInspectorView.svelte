<script lang="ts">
	import type { ActionInstance } from "$lib/ActionInstance";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import { FOLDER_ACTION, pagesIn, type Profile } from "$lib/Profile";

	import FolderInspector from "./FolderInspector.svelte";
	import LaunchAppSettings from "./LaunchAppSettings.svelte";
	import SwitchProfileInspector from "./SwitchProfileInspector.svelte";
	import { parseActionContext } from "$lib/Context";
	import { t } from "$lib/i18n";
	import { getWebserverUrl, getWebSocketPort } from "$lib/ports";
	import { inspectedInstance } from "$lib/propertyInspector";

	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";

	let iframes: { [context: string]: HTMLIFrameElement } = {};
	let iframeContainer: HTMLDivElement;
	let iframeClosePopup: HTMLButtonElement;
	let iframePopupsOpen: string[] = [];

	export let device: DeviceInfo;
	export let profile: Profile;
	export let selectedPage: number = 0;
	export let selectedFolder: number | undefined = undefined;

	async function iframeOnLoad(event: Event, instance: ActionInstance) {
		const iframe = iframes[instance.context] ?? event.target;
		const parsed = parseActionContext(instance.context);

		const position = parsed.position;
		let coordinates: { row: number; column: number };
		if (parsed.controller == "Encoder") {
			coordinates = { row: 0, column: position };
		} else {
			coordinates = { row: Math.floor(position / device.columns), column: position % device.columns };
		}

		if (instance == null || !iframe?.src || !iframe.src.startsWith(getWebserverUrl())) return;
		const info = JSON.stringify(await invoke("make_info", { plugin: instance.action.plugin, action: instance.action.uuid }));

		iframe?.contentWindow?.postMessage(
			{
				event: "connect",
				payload: [
					getWebSocketPort(),
					instance.context,
					"registerPropertyInspector",
					info,
					JSON.stringify({
						action: instance.action.uuid,
						context: instance.context,
						device: parsed.device,
						payload: {
							settings: instance.settings,
							coordinates,
							controller: parsed.controller,
							state: instance.current_state,
							isInMultiAction: parsed.index != 0,
						},
					}),
				],
			},
			getWebserverUrl(),
		);
	}

	const closePopup = (context: string) => {
		const iframe = iframes[context];
		if (iframe) {
			iframe.style.position = "";
			iframe.style.left = "";
			iframe.style.top = "";
			iframe.style.width = "100%";
			iframe.style.height = "";
			iframe.style.display = $inspectedInstance == context ? "block" : "none";
			iframe.contentWindow?.postMessage({ event: "windowClosed" }, getWebserverUrl());
		}

		iframePopupsOpen = iframePopupsOpen.filter((e) => e != context);

		if (iframePopupsOpen.length == 0) {
			iframeContainer.style.position = "";
			iframeContainer.style.width = "";
			iframeContainer.style.height = "";
			iframeContainer.style.padding = "";
			iframeContainer.style.zIndex = "0";
			iframeContainer.style.maxHeight = "";

			iframeClosePopup.style.display = "none";
		}
	};

	window.addEventListener("message", ({ data }) => {
		if (data.event == "windowOpened") {
			const iframe = iframes[data.payload];
			iframe.style.position = "absolute";
			iframe.style.left = "36px";
			iframe.style.top = "36px";
			iframe.style.width = "calc(100% - 72px)";
			iframe.style.height = "calc(100% - 72px)";
			iframe.style.display = "block";

			iframePopupsOpen.push(data.payload);

			iframeContainer.style.position = "absolute";
			iframeContainer.style.width = "100%";
			iframeContainer.style.height = "100%";
			iframeContainer.style.padding = "36px";
			iframeContainer.style.zIndex = "20";
			iframeContainer.style.maxHeight = "100vh";

			iframeClosePopup.style.display = "block";
		} else if (data.event == "windowClosed") {
			closePopup(data.payload);
		} else if (data.event == "openUrl") {
			invoke("open_url", { url: data.payload });
		} else if (data.event == "fetch") {
			function combineUint8Arrays(arrays: Uint8Array[]): Uint8Array {
				const totalLength = arrays.reduce((acc, curr) => acc + curr.length, 0);
				let mergedArray = new Uint8Array(totalLength);
				let offset = 0;

				arrays.forEach((item) => {
					mergedArray.set(item, offset);
					offset += item.length;
				});

				return mergedArray;
			}

			window
				// @ts-expect-error
				.fetchCORS(...data.payload.args)
				.then(async (response: Response) => {
					const chunks = [];
					if (response.body) {
						const reader = response.body.getReader();
						while (true) {
							const { done, value } = await reader.read();
							if (done) break;
							chunks.push(value);
						}
					}
					const body = combineUint8Arrays(chunks);

					iframes[data.payload.context]?.contentWindow?.postMessage(
						{
							event: "fetchResponse",
							payload: {
								id: data.payload.id,
								response: {
									url: response.url,
									body,
									headers: response.headers.entries().toArray(),
									status: response.status,
									statusText: response.statusText,
								},
							},
						},
						getWebserverUrl(),
					);
				})
				.catch((error: any) => {
					iframes[data.payload.context]?.contentWindow?.postMessage({ event: "fetchError", payload: { id: data.payload.id, error } }, getWebserverUrl());
				});
		}
	});

	const nonNull = <T,>(o: T | null): o is T => o != null;
	$: pages = pagesIn(profile, selectedFolder);
	$: activePage = pages[selectedPage] ?? pages[0];
	$: instances = activePage
		? activePage.keys
				.filter(nonNull)
				.reduce((prev, current) => prev.concat(current.children ? [current, ...current.children] : current), [] as ActionInstance[])
				.concat(activePage.sliders.filter(nonNull))
				.concat(activePage.infobars.filter(nonNull))
		: [];
	$: inspectedGotoPage =
		typeof $inspectedInstance == "string" ? instances.find((i) => i.context == $inspectedInstance && i.action.uuid == "opendeck.gotopage") : undefined;

	$: inspectedOpenFolder =
		typeof $inspectedInstance === "string"
			? instances.find((instance) => instance.context === $inspectedInstance && instance.action.uuid === FOLDER_ACTION)
			: undefined;
	const isSwitchProfile = (instance: ActionInstance) =>
		instance.action.plugin === "com.amansprojects.starterpack.sdPlugin" && instance.action.uuid === "com.amansprojects.starterpack.switchprofile";
	$: inspectedSwitchProfile = instances.find((instance) => instance.context === $inspectedInstance && isSwitchProfile(instance));
	$: inspectedLaunchApp = instances.find((instance) => {
		if (
			instance.context !== $inspectedInstance ||
			instance.action.uuid !== "me.amankhanna.oadesktopentry.launchapp" ||
			instance.action.plugin !== "me.amankhanna.oadesktopentry.sdPlugin"
		)
			return false;
		const context = parseActionContext(instance.context);
		return context.controller === "Keypad" && context.index === 0;
	});

	function applySwitchProfileSettings(instance: ActionInstance, settings: Record<string, unknown>) {
		instance.settings = settings;
		profile = profile;
	}

	function applyLaunchAppSetting(instance: ActionInstance, option: "close_app_on_hold" | "show_app_running", enabled: boolean) {
		instance[option] = enabled;
		profile = profile;
	}

	$: gotoTarget = selectedFolder === undefined ? (inspectedGotoPage?.settings?.page ?? 0) : (inspectedGotoPage?.settings?.pageId ?? pages[0]?.id);
	let settingsError = "";
	$: if ($inspectedInstance) settingsError = "";

	async function updateSettings(instance: ActionInstance, key: string, value: number | null) {
		const settings = { ...(instance.settings ?? {}), [key]: value };
		settingsError = "";
		try {
			await invoke("set_instance_settings", { context: instance.context, settings });
			instance.settings = settings;
			profile = profile;
		} catch (error) {
			console.error("Failed to save navigation action", error);
			settingsError = $t("folders.error");
		}
	}

	listen("plugin_reloaded", ({ payload }: { payload: string }) => {
		for (const instance of instances) {
			if (instance.action.plugin == payload && iframes[instance.context]) {
				iframes[instance.context].src += "";
				if ($inspectedInstance == instance.context) {
					invoke("switch_property_inspector", { new: instance.context });
				}
			}
		}
	});
</script>

<svelte:window
	on:keydown={(event) => {
		if (event.key == "Escape" && iframePopupsOpen.length > 0) {
			closePopup(iframePopupsOpen[iframePopupsOpen.length - 1]);
		}
	}}
/>

<div
	class="grow min-h-64 max-h-96 overflow-auto bg-neutral-800 border-t border-neutral-700 flex-col"
	class:launch-app-inspector={!!inspectedLaunchApp}
	bind:this={iframeContainer}
>
	<button
		bind:this={iframeClosePopup}
		on:click={() => closePopup(iframePopupsOpen[iframePopupsOpen.length - 1])}
		class="absolute top-2 right-2 text-2xl text-neutral-300 font-bold hidden"
	>
		✕
	</button>
	{#if inspectedGotoPage}
		<div class="flex flex-row items-center gap-3 p-4 text-sm text-neutral-200">
			<label for="gotopage-select" class="font-medium text-neutral-300">{$t("goto_page.label")}</label>
			<select
				id="gotopage-select"
				value={gotoTarget}
				on:change={(e) => updateSettings(inspectedGotoPage, selectedFolder === undefined ? "page" : "pageId", Number(e.currentTarget.value))}
				class="px-3 py-1.5 bg-neutral-900 text-neutral-200 border border-neutral-600 rounded-md"
			>
				{#if !pages.some((page, index) => (page.id ?? index) === gotoTarget)}
					<option value={gotoTarget} disabled>{$t("folders.missing_page")}</option>
				{/if}
				{#each pages as page, index}
					<option value={page.id ?? index}>{page.name ? `${index + 1} · ${page.name}` : $t("goto_page.page_n", { n: index + 1 })}</option>
				{/each}
			</select>
		</div>
	{/if}
	{#if inspectedOpenFolder}
		{#key inspectedOpenFolder.context}
			<FolderInspector {device} bind:profile instance={inspectedOpenFolder} />
		{/key}
	{/if}
	{#if inspectedSwitchProfile}
		{@const picker = inspectedSwitchProfile}
		{#key picker.context}
			<SwitchProfileInspector instance={picker} onSettings={(settings) => applySwitchProfileSettings(picker, settings)} />
		{/key}
	{/if}
	{#if settingsError}
		<p role="alert" class="px-4 text-sm text-red-300">{settingsError}</p>
	{/if}
	{#each instances as instance (instance.context)}
		{#if instance.action.property_inspector && !isSwitchProfile(instance)}
			<iframe
				title={$t("property_inspector.title")}
				class="w-full h-full hidden"
				class:block!={$inspectedInstance == instance.context}
				class:launch-app-frame={inspectedLaunchApp?.context === instance.context}
				src={getWebserverUrl(instance.action.property_inspector + "|opendeck_property_inspector")}
				name={instance.context}
				bind:this={iframes[instance.context]}
				on:load={(event) => iframeOnLoad(event, instance)}
			/>
		{/if}
	{/each}
	{#if inspectedLaunchApp}
		{@const launcher = inspectedLaunchApp}
		{#key launcher.context}
			<LaunchAppSettings instance={launcher} onSettings={(option, enabled) => applyLaunchAppSetting(launcher, option, enabled)} />
		{/key}
	{/if}
</div>

<style>
	.launch-app-inspector {
		display: flex;
		overflow: hidden;
	}

	.launch-app-frame {
		flex: 1 1 0;
		min-height: 0;
		height: 0;
		color-scheme: dark;
	}
</style>
