"use strict";

const labels = {
	editor: ["Input editor", "Editor de entradas"],
	blocks: ["Blocks", "Blocos"],
	code: ["Code", "Código"],
	trigger: ["Trigger", "Gatilho"],
	autosave: ["Automatic saving", "Salvamento automático"],
	saving: ["Saving…", "Salvando…"],
	saved: ["Saved", "Salvo"],
	retrySave: ["Retry save", "Tentar salvar novamente"],
	restore: ["Use last valid sequence", "Usar última sequência válida"],
	empty: ["Add an action to start a sequence.", "Adicione uma ação para montar a sequência."],
	add: ["+ Add action", "+ Adicionar ação"],
	stepSequence: ["Sequence", "Sequência"],
	sequence: ["RON sequence", "Sequência RON"],
	syntax: ["Syntax reference", "Referência de sintaxe"],
	example: ["In long form, the same sequence is:", "Na forma completa, a mesma sequência é:"],
	defaults: [
		"The default direction for a key or button is Click. The default scroll axis is Vertical.",
		"A direção padrão para teclas e botões é Click. O eixo padrão da rolagem é Vertical.",
	],
	keycodes: ["Key names by platform", "Nomes de teclas por plataforma"],
	inputOptions: ["Mouse and keyboard options", "Opções de mouse e teclado"],
	down: ["On key press", "Ao pressionar tecla"],
	up: ["On key release", "Ao soltar tecla"],
	dialDown: ["On dial press", "Ao pressionar encoder"],
	dialUp: ["On dial release", "Ao soltar encoder"],
	anticlockwise: ["Turn left", "Girar à esquerda"],
	clockwise: ["Turn right", "Girar à direita"],
	keyboard: ["Keyboard", "Teclado"],
	mouse: ["Mouse", "Mouse"],
	diagnostics: ["Diagnostics", "Diagnóstico"],
	Text: ["Type text", "Digitar texto"],
	Shortcut: ["Shortcut", "Atalho"],
	Key: ["Key", "Tecla"],
	Raw: ["Physical key code", "Código físico de tecla"],
	Button: ["Mouse button", "Botão do mouse"],
	MoveMouse: ["Move pointer", "Mover cursor"],
	Scroll: ["Scroll", "Rolar"],
	SmoothScroll: ["Smooth scroll", "Rolagem suave"],
	Location: ["Check pointer position", "Conferir posição do cursor"],
	MainDisplay: ["Check display size", "Conferir tamanho da tela"],
	text: ["Text", "Texto"],
	modifiers: ["Modifiers", "Modificadores"],
	action: ["Action", "Ação"],
	codeNumber: ["Key code", "Código da tecla"],
	coordinates: ["Coordinates", "Coordenadas"],
	length: ["Amount", "Quantidade"],
	axis: ["Axis", "Eixo"],
	width: ["Width", "Largura"],
	height: ["Height", "Altura"],
	character: ["Character", "Caractere"],
	Unicode: ["Typed character", "Caractere digitado"],
	Other: ["Logical key code", "Código lógico de tecla"],
	keyNumber: ["Numeric key identifier", "Identificador numérico da tecla"],
	Click: ["Press and release", "Pressionar e soltar"],
	Press: ["Press", "Pressionar"],
	Release: ["Release", "Soltar"],
	Left: ["Left", "Esquerdo"],
	Middle: ["Middle", "Central"],
	Right: ["Right", "Direito"],
	Back: ["Back", "Voltar"],
	Forward: ["Forward", "Avançar"],
	ScrollUp: ["Wheel up", "Roda para cima"],
	ScrollDown: ["Wheel down", "Roda para baixo"],
	ScrollLeft: ["Wheel left", "Roda para a esquerda"],
	ScrollRight: ["Wheel right", "Roda para a direita"],
	Abs: ["Absolute", "Absolutas"],
	Rel: ["Relative", "Relativas"],
	Vertical: ["Vertical", "Vertical"],
	Horizontal: ["Horizontal", "Horizontal"],
	moveEarlier: ["Move action earlier", "Antecipar ação"],
	moveLater: ["Move action later", "Mover ação para depois"],
	duplicate: ["Duplicate action", "Duplicar ação"],
	remove: ["Remove action", "Remover ação"],
	connecting: ["Connecting to Starter Pack…", "Conectando ao Starter Pack…"],
	disconnected: ["Connection lost. Reselect the action to reconnect.", "Conexão perdida. Selecione a ação novamente para reconectar."],
	timeout: ["Starter Pack did not respond. Try again.", "O Starter Pack não respondeu. Tente novamente."],
	invalidCode: ["Code is invalid. The last valid sequence is shown in Blocks.", "Código inválido. A aba Blocos mostra a última sequência válida."],
	invalidInitial: ["Code is invalid. Edit it in Code to open it in Blocks.", "Código inválido. Corrija na aba Código para abrir em Blocos."],
	invalidBlocks: ["Check the action fields.", "Confira os campos das ações."],
	runtimeError: ["Execution error", "Erro de execução"],
};
const directions = ["Click", "Press", "Release"];
const axes = ["Vertical", "Horizontal"];
const buttons = ["Left", "Middle", "Right", "Back", "Forward", "ScrollUp", "ScrollDown", "ScrollLeft", "ScrollRight"];
const modifiers = ["Control", "Shift", "Alt", "Meta"];
const commonKeys = [...modifiers, "Return", "Tab", "Escape", "Space", "Backspace", "Delete", "LeftArrow", "RightArrow", "UpArrow", "DownArrow"];
const i32 = [-2147483648, 2147483647];
const u16 = [0, 65535];
const u32 = [0, 4294967295];
const definitions = {
	Text: { group: "keyboard", defaults: [""], fields: [["text", "text"]] },
	Shortcut: {
		group: "keyboard",
		defaults: [["Control"], { Unicode: "a" }],
		fields: [
			["modifiers", "modifiers"],
			["Key", "key"],
		],
	},
	Key: {
		group: "keyboard",
		defaults: [{ Unicode: "a" }, "Click"],
		fields: [
			["Key", "key"],
			["action", directions],
		],
	},
	Raw: {
		group: "keyboard",
		defaults: [0, "Click"],
		fields: [
			["codeNumber", u16],
			["action", directions],
		],
	},
	Button: {
		group: "mouse",
		defaults: ["Left", "Click"],
		fields: [
			["Button", buttons],
			["action", directions],
		],
	},
	MoveMouse: {
		group: "mouse",
		defaults: [0, 0, "Rel"],
		fields: [
			["X", i32],
			["Y", i32],
			["coordinates", ["Abs", "Rel"]],
		],
	},
	Scroll: {
		group: "mouse",
		defaults: [1, "Vertical"],
		fields: [
			["length", i32],
			["axis", axes],
		],
	},
	SmoothScroll: {
		group: "mouse",
		defaults: [1, "Vertical"],
		fields: [
			["length", i32],
			["axis", axes],
		],
	},
	Location: {
		group: "diagnostics",
		defaults: [0, 0],
		fields: [
			["X", i32],
			["Y", i32],
		],
	},
	MainDisplay: {
		group: "diagnostics",
		defaults: [1920, 1080],
		fields: [
			["width", i32],
			["height", i32],
		],
	},
};

const get = (id) => document.getElementById(id);
const editor = get("editor");
const trigger = get("trigger");
const source = get("source");
const steps = get("steps");
const stepEditor = get("step-editor");
const add = get("add");
const retrySave = get("retry-save");
const restore = get("restore");
const tabs = [get("blocks-tab"), get("code-tab")];

for (const link of editor.querySelectorAll(".reference a")) {
	link.addEventListener("click", (event) => {
		event.preventDefault();
		globalThis.open(link.href, "_blank", "noopener");
	});
}

let language = 0;
let activeTab = 0;
let connected = false;
let ready = false;
let working = false;
let keyNames = [];
let settings;
let sequences;
let send;
let settingsSync;
let nextRequest = 0;
const requests = new Map();
const saveDelay = 350;
let saveQueue = Promise.resolve();

const text = (id) => labels[id]?.[language] ?? id;
const current = () => sequences?.[trigger.value];
const clone = (data) => structuredClone(data);

function element(tag, content, className) {
	const node = document.createElement(tag);
	if (content !== undefined) node.textContent = content;
	if (className) node.className = className;
	return node;
}

function show(id, message) {
	const node = get(id);
	node.textContent = message;
	node.hidden = !message;
}

function option(value, caption = text(value)) {
	const node = element("option", caption);
	node.value = value;
	return node;
}

function isDirty(sequence) {
	return sequence.blocksDirty || sequence.draft !== sequence.saved || sequence.needsConfirmation;
}

function renderControls() {
	const sequence = current();
	const locked = !connected || !ready || working || !sequence;
	trigger.disabled = locked;
	retrySave.hidden = !connected || (!sequence?.retrySave && (ready || working));
	source.disabled = locked;
	get("block-controls").disabled = locked || !sequence?.blocks || Boolean(sequence.invalid);
	for (const tab of tabs) tab.disabled = locked;
	restore.hidden = !sequence?.invalid || sequence.parsed === null;
	restore.disabled = locked;
	get("block-workspace").hidden = !sequence?.blocks?.length;
	get("empty").hidden = !sequence?.blocks || sequence.blocks.length > 0 || Boolean(sequence.invalid);
	add.hidden = activeTab !== 0 || !sequence?.blocks;
	add.disabled = locked || Boolean(sequence?.invalid);
	editor.setAttribute("aria-busy", String(working));
}

function renderFeedback() {
	const sequence = current();
	const message = sequence?.invalid
		? (sequence.parsed === null ? text("invalidInitial") : text("invalidCode")) + " " + sequence.invalid
		: (sequence?.error ?? "");
	show("edit-error", message);
	show(
		"notice",
		!connected || (!ready && working)
			? connectionClosed
				? text("disconnected")
				: text("connecting")
			: message
				? ""
				: sequence?.notice || (sequence && isDirty(sequence) ? text("saving") : text("autosave")),
	);
	renderControls();
}

function updateTabs() {
	tabs.forEach((tab, index) => {
		tab.setAttribute("aria-selected", String(activeTab === index));
		tab.tabIndex = activeTab === index ? 0 : -1;
		get(tab.getAttribute("aria-controls")).hidden = activeTab !== index;
	});
}

class PluginError extends Error {}

function request(operation, values = {}) {
	return new Promise((resolve, reject) => {
		if (!connected) return reject(Error(text("disconnected")));
		const id = ++nextRequest;
		const timeout = setTimeout(() => {
			requests.delete(id);
			reject(Error(text("timeout")));
		}, 4000);
		requests.set(id, { resolve, reject, timeout });
		try {
			send("sendToPlugin", {
				inputSimulationEditor: { id, operation, ...values },
			});
		} catch (error) {
			requests.delete(id);
			clearTimeout(timeout);
			reject(error);
		}
	});
}

async function work(operation) {
	const sequence = current();
	if (!sequence || working) return;
	working = true;
	sequence.error = "";
	sequence.notice = "";
	renderFeedback();
	try {
		await operation(sequence);
	} catch (error) {
		sequence.error = error.message;
	} finally {
		working = false;
		renderFeedback();
	}
}

function queueSave(sequence, delay = saveDelay) {
	clearTimeout(sequence.saveTimer);
	sequence.saveTimer = setTimeout(() => void autosave(sequence), delay);
}

function flushSave(sequence) {
	if (!sequence) return;
	clearTimeout(sequence.saveTimer);
	void autosave(sequence);
}

async function autosave(sequence) {
	const { revision } = sequence;
	if (!connected || !ready || !isDirty(sequence) || sequence.savingRevision === revision || sequence.invalid) return;
	sequence.savingRevision = revision;
	sequence.retrySave = false;
	const snapshot = { ...sequence };
	try {
		if (snapshot.blocksDirty) await writeCode(snapshot);
		else await readCode(snapshot);
		if (revision !== sequence.revision) return;
		if (snapshot.invalid) {
			sequence.invalid = snapshot.invalid;
			return;
		}
		await (saveQueue = saveQueue
			.catch(() => {})
			.then(async () => {
				if (revision !== sequence.revision) return;
				if (snapshot.draft !== sequence.saved || sequence.needsConfirmation) {
					const change = { [sequence.field]: snapshot.draft };
					const payload = { ...settings, ...change };
					sequence.needsConfirmation = true;
					const confirmation = settingsSync.write(payload, change);
					settings = payload;
					const confirmed = await confirmation;
					sequence.saved = snapshot.draft;
					sequence.needsConfirmation = false;
					settings = confirmed;
				}
				if (revision !== sequence.revision) {
					if (isDirty(sequence)) queueSave(sequence, 0);
					return;
				}
				sequence.blocks = snapshot.blocks;
				sequence.draft = snapshot.draft;
				sequence.parsed = snapshot.parsed;
				sequence.blocksDirty = false;
				sequence.error = "";
				sequence.notice = text("saved");
			}));
	} catch (error) {
		if (revision === sequence.revision) {
			sequence.error = error.message;
			sequence.retrySave = !(error instanceof PluginError);
		}
	} finally {
		if (sequence.savingRevision === revision) sequence.savingRevision = undefined;
		renderFeedback();
	}
}

function block(type, values) {
	return { type, values };
}

function keyValueLabel(value) {
	if (typeof value === "string") {
		return (
			{
				Control: "Ctrl",
				Return: "Enter",
				Meta: "Super / Cmd",
			}[value] ?? value
		);
	}
	if (value?.Unicode !== undefined) return value.Unicode || "…";
	return value?.Other === null ? "…" : "#" + value?.Other;
}

function fromTokens(tokens) {
	const output = [];
	for (let index = 0; index < tokens.length; index++) {
		const pressed = [];
		let cursor = index;
		while (modifiers.includes(tokens[cursor]?.Key?.[0]) && tokens[cursor].Key[1] === "Press" && !pressed.includes(tokens[cursor].Key[0])) {
			pressed.push(tokens[cursor].Key[0]);
			cursor++;
		}
		const clicked = tokens[cursor]?.Key;
		const released =
			pressed.length &&
			clicked?.[1] === "Click" &&
			!pressed.includes(clicked[0]) &&
			pressed.every((key, offset) => {
				const release = tokens[cursor + pressed.length - offset]?.Key;
				return release?.[0] === key && release[1] === "Release";
			});
		if (released) {
			output.push(block("Shortcut", [pressed, clicked[0]]));
			index = cursor + pressed.length;
		} else {
			const [type, value] = Object.entries(tokens[index])[0];
			output.push(block(type, type === "Text" ? [value] : value));
		}
	}
	return output;
}

function toTokens(blocks) {
	return blocks.flatMap(({ type, values }) => {
		if (type === "Shortcut") {
			const [pressed, key] = values;
			return [
				...pressed.map((modifier) => ({ Key: [modifier, "Press"] })),
				{ Key: [key, "Click"] },
				...[...pressed].reverse().map((modifier) => ({
					Key: [modifier, "Release"],
				})),
			];
		}
		return [{ [type]: type === "Text" ? values[0] : values }];
	});
}

async function readCode(sequence) {
	if (sequence.draft === sequence.parsed) {
		sequence.invalid = "";
		return;
	}
	if (!sequence.draft.trim()) {
		sequence.blocks = [];
	} else {
		try {
			const tokens = await request("parse", { source: sequence.draft });
			sequence.blocks = fromTokens(tokens);
		} catch (error) {
			if (!(error instanceof PluginError)) throw error;
			sequence.invalid = error.message;
			return;
		}
	}
	sequence.parsed = sequence.draft;
	sequence.invalid = "";
}

async function writeCode(sequence) {
	if (!sequence.blocksDirty) return;
	try {
		const tokens = toTokens(sequence.blocks);
		sequence.draft = tokens.length ? await request("format", { tokens }) : "";
		sequence.parsed = sequence.draft;
		sequence.blocksDirty = false;
	} catch (error) {
		if (error instanceof PluginError) {
			throw new PluginError(text("invalidBlocks") + " " + error.message);
		}
		throw error;
	}
}

function actionButton(symbol, name, callback, disabled = false) {
	const button = element("button", symbol);
	button.type = "button";
	button.title = text(name);
	button.setAttribute("aria-label", text(name));
	button.disabled = disabled;
	button.addEventListener("click", callback);
	return button;
}

function selectField(values, value, change, caption = text) {
	const select = element("select");
	select.append(...values.map((item) => option(item, caption(item))));
	select.value = value;
	select.addEventListener("change", () => change(select.value));
	return select;
}

function labeled(name, control, className) {
	const label = element("label", undefined, className);
	label.append(element("span", text(name)), control);
	return label;
}

function numberField(value, bounds, change) {
	const input = element("input");
	input.type = "number";
	[input.min, input.max] = bounds;
	input.step = "1";
	input.required = true;
	input.value = value ?? "";
	input.addEventListener("input", () => change(input.validity.valid ? input.valueAsNumber : null));
	return input;
}

function keyFields(fields, name, value, change) {
	const named = typeof value === "string";
	const mode = named ? value : Object.keys(value)[0];
	const select = element("select");
	const keys = new Set([...keyNames, ...(named ? [value] : [])]);
	const popular = commonKeys.filter((key) => keys.delete(key));
	const stored = [option("Unicode"), option("Other"), ...popular.map((key) => option(key, keyValueLabel(key)))];
	select.append(...stored, ...[...keys].sort().map((key) => option(key, keyValueLabel(key))));
	select.value = mode;
	const detail = element("div");
	function renderDetail() {
		detail.replaceChildren();
		detail.hidden = typeof value === "string";
		if (value?.Unicode !== undefined) {
			const input = element("input");
			input.value = value.Unicode;
			input.required = true;
			input.addEventListener("input", () => change({ Unicode: input.value }));
			detail.append(labeled("character", input));
		} else if (value?.Other !== undefined) {
			detail.append(
				labeled(
					"keyNumber",
					numberField(value.Other, u32, (number) => change({ Other: number })),
				),
			);
		}
	}
	select.addEventListener("change", () => {
		value = select.value === "Unicode" ? { Unicode: "a" } : select.value === "Other" ? { Other: 0 } : select.value;
		change(value);
		renderDetail();
	});
	fields.append(labeled(name, select), detail);
	renderDetail();
}

function summaryOf(block) {
	const { type, values } = block;
	if (type === "Text") return values[0];
	if (type === "Shortcut") {
		return [...values[0], values[1]].map(keyValueLabel).join(" + ");
	}
	if (type === "Key") return keyValueLabel(values[0]) + " · " + text(values[1]);
	if (type === "Button" && values[1] === "Click") {
		const click = {
			Left: ["Left click", "Clique esquerdo"],
			Middle: ["Middle click", "Clique central"],
			Right: ["Right click", "Clique direito"],
		}[values[0]];
		if (click) return click[language];
	}
	return values.map((value) => (typeof value === "string" ? text(value) : (value ?? "…"))).join(" · ");
}

function renderBlocks(focusIndex) {
	const sequence = current();
	const blocks = sequence?.blocks ?? [];
	if (sequence) sequence.selectedStep = Math.max(0, Math.min(focusIndex ?? sequence.selectedStep ?? 0, blocks.length - 1));
	steps.replaceChildren(...blocks.map((step, index) => renderCard(sequence, step, index)));
	renderSelectedStep(sequence);
	renderControls();
	if (blocks.length) revealCard(sequence.selectedStep, focusIndex !== undefined);
	else if (focusIndex !== undefined) add.focus();
}

function revealCard(index, focus) {
	const card = steps.children[index];
	if (focus) card.firstElementChild.focus({ preventScroll: true });
	const visible = steps.getBoundingClientRect();
	const bounds = card.getBoundingClientRect();
	const top = bounds.top - (visible.top + 3);
	const bottom = bounds.bottom - (visible.bottom - 3);
	if (top < 0) steps.scrollTop += top;
	else if (bottom > 0) steps.scrollTop += bottom;
}

function selectStep(sequence, index, focus = false) {
	if (sequence.selectedStep !== index) {
		const previous = steps.children[sequence.selectedStep]?.firstElementChild;
		if (previous) {
			previous.setAttribute("aria-pressed", "false");
			previous.tabIndex = -1;
		}
		sequence.selectedStep = index;
		const selected = steps.children[index].firstElementChild;
		selected.setAttribute("aria-pressed", "true");
		selected.tabIndex = 0;
		renderSelectedStep(sequence);
	}
	revealCard(index, focus);
}

steps.addEventListener("keydown", (event) => {
	if (!event.target.closest(".step-toggle") || !["ArrowUp", "ArrowDown", "Home", "End"].includes(event.key)) return;
	event.preventDefault();
	const sequence = current();
	const last = sequence.blocks.length - 1;
	const offset = event.key === "ArrowUp" ? -1 : 1;
	const index = event.key === "Home" ? 0 : event.key === "End" ? last : Math.max(0, Math.min(last, sequence.selectedStep + offset));
	selectStep(sequence, index, true);
});

function markEdited(sequence) {
	sequence.blocksDirty = true;
	scheduleEdit(sequence);
}

function scheduleEdit(sequence) {
	sequence.revision++;
	sequence.notice = "";
	sequence.error = "";
	sequence.retrySave = false;
	renderFeedback();
	queueSave(sequence);
}

function renderCard(sequence, step, index) {
	const row = element("li", undefined, "step");
	const toggle = element("button", undefined, "step-toggle");
	toggle.type = "button";
	toggle.tabIndex = sequence.selectedStep === index ? 0 : -1;
	toggle.setAttribute("aria-pressed", String(sequence.selectedStep === index));
	toggle.setAttribute("aria-controls", stepEditor.id);
	toggle.append(element("span", text(step.type), "type"), element("span", summaryOf(step), "summary"));
	toggle.addEventListener("click", () => selectStep(sequence, index, true));
	row.append(toggle);
	return row;
}

function renderSelectedStep(sequence) {
	const index = sequence?.selectedStep;
	const blocks = sequence?.blocks;
	const step = blocks?.[index];
	stepEditor.replaceChildren();
	stepEditor.hidden = !step;
	if (!step) return;
	const header = element("header", undefined, "step-header");
	const title = element("h2", text(step.type));
	title.id = "step-title";
	const fields = element("div", undefined, "step-fields");
	if (step.type === "Shortcut") fields.classList.add("shortcut-fields");
	const move = (offset) => {
		blocks.splice(index + offset, 0, ...blocks.splice(index, 1));
		markEdited(sequence);
		renderBlocks(index + offset);
	};
	const actions = element("div", undefined, "step-actions");
	actions.append(
		actionButton("↑", "moveEarlier", () => move(-1), index === 0),
		actionButton("↓", "moveLater", () => move(1), index === blocks.length - 1),
		actionButton("⧉", "duplicate", () => {
			blocks.splice(index + 1, 0, clone(step));
			markEdited(sequence);
			renderBlocks(index + 1);
		}),
		actionButton("×", "remove", () => {
			blocks.splice(index, 1);
			markEdited(sequence);
			renderBlocks(Math.min(index, blocks.length - 1));
		}),
	);
	header.append(title, actions);
	stepEditor.append(header, fields);
	const summary = steps.children[index].querySelector(".summary");
	definitions[step.type].fields.forEach(([name, kind], fieldIndex) => {
		const value = step.values[fieldIndex];
		const change = (next) => {
			step.values[fieldIndex] = next;
			summary.textContent = summaryOf(step);
			markEdited(sequence);
		};
		if (kind === "key") {
			const controls = element("div", undefined, "key-fields");
			keyFields(controls, name, value, change);
			fields.append(controls);
		} else if (kind === "modifiers") {
			const group = element("fieldset", undefined, "modifiers");
			group.append(element("legend", text(name)));
			for (const modifier of modifiers) {
				const label = element("label", undefined, "modifier");
				const input = element("input");
				input.type = "checkbox";
				input.checked = value.includes(modifier);
				input.addEventListener("change", () => {
					const selected = step.values[fieldIndex];
					change(input.checked ? [...selected, modifier] : selected.filter((key) => key !== modifier));
				});
				label.append(input, element("span", keyValueLabel(modifier)));
				group.append(label);
			}
			fields.append(group);
		} else if (kind === "text") {
			const input = element("textarea");
			input.rows = 2;
			input.value = value;
			input.addEventListener("input", () => change(input.value));
			fields.append(labeled(name, input, "wide"));
		} else {
			const control = typeof kind[0] === "number" ? numberField(value, kind, change) : selectField(kind, value, change);
			fields.append(labeled(name, control));
		}
	});
}

async function openTab(index) {
	if (index === activeTab) return;
	flushSave(current());
	await work(async (sequence) => {
		if (index === 1) await writeCode(sequence);
		else {
			await readCode(sequence);
			renderBlocks();
		}
		source.value = sequence.draft;
		activeTab = index;
		updateTabs();
	});
	tabs[activeTab].focus();
}

tabs.forEach((tab, index) => tab.addEventListener("click", () => void openTab(index)));
get("editor")
	.querySelector('[role="tablist"]')
	.addEventListener("keydown", (event) => {
		if (!["ArrowLeft", "ArrowRight", "Home", "End"].includes(event.key)) return;
		event.preventDefault();
		const index = event.key === "Home" ? 0 : event.key === "End" ? 1 : 1 - activeTab;
		void openTab(index);
	});

let previousTrigger = "";
trigger.addEventListener("change", () => {
	flushSave(sequences[previousTrigger]);
	previousTrigger = trigger.value;
	const sequence = current();
	source.value = sequence.draft;
	renderBlocks();
	if (activeTab === 1 && sequence.blocksDirty) {
		void work(async () => {
			try {
				await writeCode(sequence);
				source.value = sequence.draft;
			} catch (error) {
				activeTab = 0;
				updateTabs();
				throw error;
			}
		});
	} else if (activeTab === 0 && !sequence.blocksDirty) {
		void work(async () => {
			await readCode(sequence);
			renderBlocks();
		});
	} else renderFeedback();
});

source.addEventListener("input", () => {
	const sequence = current();
	sequence.draft = source.value;
	sequence.invalid = "";
	scheduleEdit(sequence);
});

editor.addEventListener("focusout", (event) => {
	if (event.target.matches("textarea, input")) flushSave(current());
});

add.addEventListener("change", () => {
	const type = add.value;
	if (!definitions[type]) return;
	add.value = "";
	const sequence = current();
	const added = block(type, clone(definitions[type].defaults));
	sequence.blocks.push(added);
	markEdited(sequence);
	renderBlocks(sequence.blocks.length - 1);
});

restore.addEventListener("click", () => {
	const sequence = current();
	sequence.draft = sequence.parsed;
	sequence.invalid = "";
	source.value = sequence.draft;
	renderBlocks(0);
	scheduleEdit(sequence);
});

function loadSettings() {
	void work(async (sequence) => {
		settings = await settingsSync.read();
		for (const item of Object.values(sequences)) {
			const value = settings[item.field];
			item.draft = item.saved = typeof value === "string" ? value : "";
		}
		source.value = sequence.draft;
		const keys = request("keys").then(
			(value) => {
				keyNames = value;
			},
			() => {},
		);
		await readCode(sequence);
		await keys;
		ready = true;
		renderBlocks();
	});
}

retrySave.addEventListener("click", () => {
	if (ready) flushSave(current());
	else loadSettings();
});

let connectionClosed = false;

globalThis.connectElgatoStreamDeckSocket = function (inPort, inPropertyInspectorUUID, inRegisterEvent, inInfo, inActionInfo) {
	const info = JSON.parse(inInfo);
	const action = JSON.parse(inActionInfo);
	const locale = info.application?.openDeckLanguage ?? info.application?.language ?? navigator.language;
	language = /^pt(?:[-_]|$)/i.test(locale) ? 1 : 0;
	document.documentElement.lang = language ? "pt-BR" : "en";
	for (const node of document.querySelectorAll("[data-text]")) {
		node.textContent = text(node.dataset.text);
	}
	for (const node of document.querySelectorAll("[data-label]")) {
		node.setAttribute("aria-label", text(node.dataset.label));
	}
	settings = action.payload.settings ?? {};
	const encoder = action.payload.controller === "Encoder";
	const fields = encoder ? ["down", "up", "anticlockwise", "clockwise"] : ["down", "up"];
	sequences = Object.fromEntries(
		fields.map((name) => {
			const saved = typeof settings[name] === "string" ? settings[name] : "";
			return [
				name,
				{
					field: name,
					revision: 0,
					saved,
					draft: saved,
					parsed: null,
					blocks: null,
					invalid: "",
					notice: "",
					error: "",
					blocksDirty: false,
				},
			];
		}),
	);
	trigger.replaceChildren(...fields.map((name) => option(name, text(encoder && name === "down" ? "dialDown" : encoder && name === "up" ? "dialUp" : name))));
	previousTrigger = trigger.value;
	add.replaceChildren(
		option("", text("add")),
		...["keyboard", "mouse", "diagnostics"].map((group) => {
			const node = element("optgroup");
			node.label = text(group);
			node.append(
				...Object.keys(definitions)
					.filter((type) => definitions[type].group === group)
					.map((type) => option(type)),
			);
			return node;
		}),
	);
	source.value = current().draft;
	renderFeedback();

	const websocket = new WebSocket("ws://127.0.0.1:" + inPort);
	send = (event, payload) => {
		if (websocket.readyState !== WebSocket.OPEN) {
			throw Error(text("disconnected"));
		}
		websocket.send(JSON.stringify({ event, context: action.context, payload }));
	};
	settingsSync = globalThis.createInspectorSettings(send, action.context, text("timeout"));
	websocket.onopen = () => {
		websocket.send(JSON.stringify({ event: inRegisterEvent, uuid: inPropertyInspectorUUID }));
		connected = true;
		loadSettings();
	};
	websocket.onmessage = (event) => {
		const message = JSON.parse(event.data);
		if (settingsSync.receive(message)) return;
		if (message.event !== "sendToPropertyInspector") return;
		const payload = message.payload;
		const reply = payload?.inputSimulationEditor;
		if (reply) {
			const pending = requests.get(reply.id);
			if (!pending) return;
			clearTimeout(pending.timeout);
			requests.delete(reply.id);
			if (reply.error) pending.reject(new PluginError(reply.error));
			else pending.resolve(reply.value);
		} else if (payload && Object.hasOwn(payload, "error")) {
			show("runtime-error", payload.error ? text("runtimeError") + " · " + payload.error : "");
		}
	};
	websocket.onclose = () => {
		connected = false;
		connectionClosed = true;
		settingsSync.close(Error(text("disconnected")));
		for (const pending of requests.values()) {
			clearTimeout(pending.timeout);
			pending.reject(Error(text("disconnected")));
		}
		requests.clear();
		renderFeedback();
	};
};
