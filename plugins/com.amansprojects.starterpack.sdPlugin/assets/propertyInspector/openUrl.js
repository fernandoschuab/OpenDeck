"use strict";

globalThis.connectElgatoStreamDeckSocket = function (port, context, registerEvent, infoJson, actionJson) {
	const info = JSON.parse(infoJson);
	const action = JSON.parse(actionJson);
	const locale = info.application?.openDeckLanguage ?? info.application?.language ?? navigator.language;
	const pt = /^pt(?:[-_]|$)/i.test(locale);
	const encoder = action.payload.controller === "Encoder";
	const get = (id) => document.getElementById(id);
	const fields = encoder ? ["down", "up", "anticlockwise", "clockwise"] : ["down", "up"];
	const browser = get("browser");
	const fetchIcon = get("fetch-icon");
	const panel = get("open-url-fields");
	const status = get("save-status");
	const saveError = get("save-error");
	const retry = get("retry-url-save");
	const names = {
		down: encoder ? (pt ? "Pressionar encoder" : "Dial press") : pt ? "Pressionar tecla" : "Key press",
		up: encoder ? (pt ? "Soltar encoder" : "Dial release") : pt ? "Soltar tecla" : "Key release",
		anticlockwise: pt ? "Girar à esquerda" : "Turn left",
		clockwise: pt ? "Girar à direita" : "Turn right",
	};
	const labels = {
		loading: pt ? "Carregando configurações…" : "Loading settings…",
		autosave: pt ? "Salvamento automático" : "Automatic saving",
		saving: pt ? "Salvando…" : "Saving…",
		saved: pt ? "Salvo" : "Saved",
		timeout: pt ? "O OpenDeck não confirmou as configurações. Tente novamente." : "OpenDeck did not confirm the settings. Try again.",
		disconnected: pt ? "Conexão perdida. Selecione a ação novamente." : "Connection lost. Reselect the action.",
	};

	let settings = {};
	let unconfirmed = {};
	let ready = false;
	let saving = false;
	let revision = 0;
	let timer;

	document.documentElement.lang = pt ? "pt-BR" : "en";
	get("encoder").hidden = !encoder;
	for (const field of fields) {
		get(field + "-label").textContent = names[field];
		get(field).addEventListener("input", () => scheduleSave());
		get(field).addEventListener("blur", flushSave);
		get(field).addEventListener("keydown", (event) => {
			if (event.key === "Enter" && !event.isComposing) flushSave();
		});
	}
	get("browser-label").textContent = pt ? "Navegador" : "Browser";
	get("icon-label").textContent = pt ? "Buscar e aplicar ícone da página" : "Fetch and apply the page icon";
	get("icon-hint").textContent = pt ? "Usa o primeiro endereço HTTP(S) preenchido." : "Uses the first HTTP(S) address entered.";
	retry.textContent = pt ? "Tentar novamente" : "Retry";
	status.textContent = labels.loading;

	const choices = info.openDeckBrowsers ?? [];
	browser.add(new Option(pt ? "Padrão do sistema" : "System default", ""));
	for (const { name, id } of choices) {
		const duplicate = choices.some((choice) => choice.id !== id && choice.name === name);
		browser.add(new Option(duplicate ? name + " (" + id + ")" : name, id));
	}

	const socket = new WebSocket("ws://127.0.0.1:" + port);
	const settingsSync = globalThis.createInspectorSettings(
		(event, payload) => {
			if (socket.readyState !== WebSocket.OPEN) throw Error(labels.disconnected);
			socket.send(JSON.stringify({ event, context: action.context, payload }));
		},
		action.context,
		labels.timeout,
	);

	function displayError(message, canRetry) {
		saveError.textContent = message;
		saveError.hidden = !message;
		retry.hidden = !message || !canRetry;
		if (message) status.textContent = "";
	}

	async function loadSettings() {
		displayError("", false);
		status.textContent = labels.loading;
		try {
			settings = await settingsSync.read();
			for (const field of fields) get(field).value = settings[field] ?? "";
			if (settings.browser && !Array.from(browser.options).some((option) => option.value === settings.browser)) {
				browser.add(new Option(pt ? "Navegador indisponível" : "Unavailable browser", settings.browser));
			}
			browser.value = settings.browser ?? "";
			fetchIcon.checked = settings.fetchIcon !== false;
			ready = true;
			panel.disabled = false;
			status.textContent = labels.autosave;
		} catch (error) {
			displayError(error.message, socket.readyState === WebSocket.OPEN);
		}
	}

	function scheduleSave(delay = 350) {
		revision++;
		displayError("", false);
		status.textContent = labels.saving;
		clearTimeout(timer);
		timer = setTimeout(() => void save(), delay);
	}

	function flushSave() {
		clearTimeout(timer);
		void save();
	}

	async function save() {
		if (!ready || saving || socket.readyState !== WebSocket.OPEN) return;
		const version = revision;
		const changed = {};
		for (const field of fields) {
			const url = get(field).value.trim();
			if (url !== (settings[field] ?? "") || Object.hasOwn(unconfirmed, field)) changed[field] = url;
		}
		if (browser.value !== (settings.browser ?? "") || Object.hasOwn(unconfirmed, "browser")) changed.browser = browser.value;
		if (fetchIcon.checked !== (settings.fetchIcon !== false) || Object.hasOwn(unconfirmed, "fetchIcon")) changed.fetchIcon = fetchIcon.checked;
		if (!Object.keys(changed).length) {
			if (status.textContent === labels.saving) status.textContent = labels.saved;
			return;
		}

		saving = true;
		displayError("", false);
		status.textContent = labels.saving;
		try {
			unconfirmed = changed;
			settings = await settingsSync.write({ ...settings, ...changed }, changed);
			unconfirmed = {};
			if (version === revision) status.textContent = labels.saved;
		} catch (error) {
			if (version === revision) displayError(error.message, socket.readyState === WebSocket.OPEN);
		} finally {
			saving = false;
			if (version !== revision) {
				clearTimeout(timer);
				timer = setTimeout(() => void save(), 0);
			}
		}
	}

	browser.addEventListener("change", () => scheduleSave(0));
	fetchIcon.addEventListener("change", () => scheduleSave(0));
	retry.addEventListener("click", () => {
		if (ready) flushSave();
		else void loadSettings();
	});

	socket.onopen = () => {
		socket.send(JSON.stringify({ event: registerEvent, uuid: context }));
		void loadSettings();
	};
	socket.onmessage = (event) => settingsSync.receive(JSON.parse(event.data));
	socket.onclose = () => {
		ready = false;
		clearTimeout(timer);
		panel.disabled = true;
		settingsSync.close(Error(labels.disconnected));
		displayError(labels.disconnected, false);
	};
};
