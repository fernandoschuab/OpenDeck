import type { ActionState } from "./ActionState.ts";
import type { Context } from "./Context.ts";

import { getWebserverUrl } from "./ports.ts";

import { invoke } from "@tauri-apps/api/core";

export function getImage(image: string | undefined, fallback: string | undefined): string {
	if (!image) return fallback ? getImage(fallback, undefined) : "/alert.png";
	if (image.startsWith("opendeck/")) return image.replace("opendeck", "");
	if (!image.startsWith("data:")) return getWebserverUrl(image);
	const svgxmlre = /^data:image\/svg\+xml(?!.*?;base64.*?)(?:;[\w=]*)*,(.+)/;
	const base64re = /^data:image\/(apng|avif|gif|jpeg|png|svg\+xml|webp|bmp|x-icon|tiff);base64,([A-Za-z0-9+/]+={0,2})?/;
	if (svgxmlre.test(image)) {
		let svg = (svgxmlre.exec(image) as RegExpExecArray)[1].replace(/\;$/, "");
		try {
			svg = decodeURIComponent(svg);
		} finally {
			image = "data:image/svg+xml," + encodeURIComponent(svg);
		}
	}
	if (base64re.test(image)) {
		const exec = base64re.exec(image)!;
		if (!exec[2]) return fallback ? getImage(fallback, undefined) : "/alert.png";
		else image = exec[0];
	}
	return image;
}

export class CanvasLock {
	currentLock = Promise.resolve();
	async lock() {
		let unlockNext: () => void;
		const willLock = new Promise<void>((resolve) => (unlockNext = resolve));
		const previousLock = this.currentLock;
		this.currentLock = willLock;
		await previousLock;
		return unlockNext!;
	}
}

type CanvasArtwork = {
	source: string | undefined;
	fallback: string | undefined;
	process: boolean;
	image: Promise<HTMLImageElement>;
	mask?: HTMLCanvasElement;
	tinted?: HTMLCanvasElement;
	colour?: string;
	encoder?: { colour: string | null; scale: number; image: string };
};

const artworkCache = new WeakMap<HTMLCanvasElement, CanvasArtwork>();
const renderRequests = new WeakMap<HTMLCanvasElement, object>();

function loadImage(source: string): Promise<HTMLImageElement> {
	return new Promise((resolve, reject) => {
		const image = new Image();
		image.crossOrigin = "anonymous";
		image.onload = () => resolve(image);
		image.onerror = reject;
		image.src = source;
	});
}

function artworkFor(canvas: HTMLCanvasElement, source: string | undefined, fallback: string | undefined, process: boolean): CanvasArtwork {
	const previous = artworkCache.get(canvas);
	if (previous && previous.source === source && previous.fallback === fallback && previous.process === process) return previous;
	const entry: CanvasArtwork = { source, fallback, process, image: loadImage(process ? getImage(source, fallback) : (source ?? "")) };
	artworkCache.set(canvas, entry);
	return entry;
}

function tintArtwork(artwork: CanvasArtwork, image: HTMLImageElement, colour: string): HTMLCanvasElement | HTMLImageElement {
	if (!artwork.mask) {
		const mask = document.createElement("canvas");
		const scale = 288 / Math.max(1, image.naturalWidth, image.naturalHeight);
		mask.width = Math.max(1, Math.round(image.naturalWidth * scale));
		mask.height = Math.max(1, Math.round(image.naturalHeight * scale));
		const context = mask.getContext("2d");
		if (!context) return image;
		context.drawImage(image, 0, 0, mask.width, mask.height);
		artwork.mask = mask;
		artwork.tinted = document.createElement("canvas");
		artwork.tinted.width = mask.width;
		artwork.tinted.height = mask.height;
	}
	const tinted = artwork.tinted!;
	if (artwork.colour !== colour) {
		const context = tinted.getContext("2d");
		if (!context) return image;
		context.clearRect(0, 0, tinted.width, tinted.height);
		context.drawImage(artwork.mask, 0, 0);
		context.globalCompositeOperation = "source-in";
		context.fillStyle = colour;
		context.fillRect(0, 0, tinted.width, tinted.height);
		context.globalCompositeOperation = "source-over";
		artwork.colour = colour;
	}
	return tinted;
}

function encoderArtwork(artwork: CanvasArtwork, icon: HTMLImageElement | HTMLCanvasElement, colour: string | null, scale: number) {
	if (artwork.encoder?.colour === colour && artwork.encoder.scale === scale) return artwork.encoder;
	const canvas = document.createElement("canvas");
	const width = icon instanceof HTMLImageElement ? icon.naturalWidth : icon.width;
	const height = icon instanceof HTMLImageElement ? icon.naturalHeight : icon.height;
	const factor = 288 / Math.max(width, height);
	canvas.width = Math.max(1, Math.round(width * factor));
	canvas.height = Math.max(1, Math.round(height * factor));
	const context = canvas.getContext("2d");
	if (!context) return;
	context.imageSmoothingQuality = "high";
	const scaledWidth = (canvas.width * scale) / 100;
	const scaledHeight = (canvas.height * scale) / 100;
	context.drawImage(icon, (canvas.width - scaledWidth) / 2, (canvas.height - scaledHeight) / 2, scaledWidth, scaledHeight);
	artwork.encoder = { colour, scale, image: canvas.toDataURL("image/png") };
	return artwork.encoder;
}

export async function renderImage(
	canvas: HTMLCanvasElement | null,
	slotContext: Context | null,
	state: ActionState,
	fallback: string | undefined,
	showOk: boolean,
	showAlert: boolean,
	processImage: boolean,
	active: boolean,
	pressed: boolean,
	rotation?: number,
	appRunning = false,
) {
	// Create canvas
	let scale = 1;
	if (!canvas) {
		canvas = document.createElement("canvas");
		canvas.width = 144;
		canvas.height = 144;
	} else {
		// Use height for scale to handle rectangular infobar canvases
		scale = canvas.height / 144;
	}

	const context = canvas.getContext("2d");
	if (!context) return;

	const request = {};
	renderRequests.set(canvas, request);
	const artwork = artworkFor(canvas, state.image_override ?? state.image, fallback, processImage);
	let image: HTMLImageElement | undefined;
	try {
		image = await artwork.image;
	} catch {
		if (artworkCache.get(canvas) === artwork) artworkCache.delete(canvas);
		showAlert = true;
	}
	if (renderRequests.get(canvas) !== request) return;

	context.clearRect(0, 0, canvas.width, canvas.height);
	if (state.background_colour !== "transparent") {
		context.fillStyle = state.background_colour;
		context.fillRect(0, 0, canvas.width, canvas.height);
	}

	context.save();
	if (rotation) {
		context.translate(canvas.width / 2, canvas.height / 2);
		context.rotate((rotation * Math.PI) / 180);
		context.translate(-canvas.width / 2, -canvas.height / 2);
	}

	let encoderIcon: CanvasArtwork["encoder"];
	if (image) {
		const colour = state.icon_colour;
		const icon = colour ? tintArtwork(artwork, image, colour) : image;
		context.imageSmoothingQuality = "high";
		const imageScale = Math.max(10, state.image_scale || 100);
		const width = (canvas.width * imageScale) / 100;
		const height = (canvas.height * imageScale) / 100;
		context.drawImage(icon, (canvas.width - width) / 2, (canvas.height - height) / 2, width, height);

		if (active && slotContext?.controller === "Encoder" && (colour || (state.image_override && imageScale !== 100))) {
			encoderIcon = encoderArtwork(artwork, icon, colour ?? null, imageScale);
		}
	}

	// Draw text
	if (state.show) {
		const textSource = state.text_override || state.text;
		const size = state.size * 2 * scale;
		context.textAlign = "center";
		context.font =
			(state.style.includes("Bold") ? "bold " : "") + (state.style.includes("Italic") ? "italic " : "") + `${size}px "${state.family}", sans-serif`;
		context.fillStyle = state.colour;
		context.strokeStyle = state.stroke_colour;
		context.lineWidth = state.stroke_size * scale;
		context.textBaseline = "top";
		const x = canvas.width / 2;
		let y = canvas.height / 2 - size * textSource.split("\n").length * 0.5;
		switch (state.alignment) {
			case "top":
				y = context.lineWidth;
				break;
			case "bottom":
				y = canvas.height - size * textSource.split("\n").length - context.lineWidth;
				break;
		}
		for (const [index, line] of Object.entries(textSource.split("\n"))) {
			context.strokeText(line, x, y + size * parseInt(index));
			context.fillText(line, x, y + size * parseInt(index));
			if (state.underline) {
				const width = context.measureText(line).width;
				// Set to black for the outline, since it uses the same fill style info as the text colour.
				context.fillStyle = "black";
				context.fillRect(x - width / 2 - 3, y + size * parseInt(index) + size, width + 6, 9);
				// Reset to the user's choice of text colour.
				context.fillStyle = state.colour;
				context.fillRect(x - width / 2, y + size * parseInt(index) + size + 4, width, 3);
			}
		}
	}

	if (showOk) {
		const okImage = document.createElement("img");
		okImage.crossOrigin = "anonymous";
		okImage.src = "/ok.png";
		await new Promise((resolve) => {
			okImage.onload = resolve;
		});
		context.drawImage(okImage, 0, 0, canvas.width, canvas.height);
	}

	if (showAlert) {
		const alertImage = document.createElement("img");
		alertImage.crossOrigin = "anonymous";
		alertImage.src = "/alert.png";
		await new Promise((resolve) => {
			alertImage.onload = resolve;
		});
		context.drawImage(alertImage, 0, 0, canvas.width, canvas.height);
	}

	// Make the image smaller while the button is pressed.
	if (pressed) {
		const smallCanvas = document.createElement("canvas");
		smallCanvas.width = canvas.width;
		smallCanvas.height = canvas.height;
		const newContext = smallCanvas.getContext("2d");
		const margin = 0.1;
		if (newContext) {
			newContext.drawImage(canvas, canvas.width * margin, canvas.height * margin, canvas.width * (1 - margin * 2), canvas.height * (1 - margin * 2));
			context.resetTransform(); // rotate canvas back to original rotation
			context.clearRect(0, 0, canvas.width, canvas.height);
			context.drawImage(smallCanvas, 0, 0);
		}
	}

	context.restore();
	if (appRunning) {
		context.beginPath();
		context.arc(canvas.width - 18 * scale, 18 * scale, 8 * scale, 0, 2 * Math.PI);
		context.lineWidth = 3 * scale;
		context.strokeStyle = "#123224";
		context.fillStyle = "#48e597";
		context.fill();
		context.stroke();
	}

	if (active && slotContext) {
		const image = canvas.toDataURL("image/jpeg");
		setTimeout(() => {
			if (canvas.isConnected && renderRequests.get(canvas) === request) void invoke("update_image", { context: slotContext, image, encoderIcon });
		}, 10);
	}
}

export async function resizeImage(source: string): Promise<string | undefined> {
	const canvas = document.createElement("canvas");
	canvas.width = 288;
	canvas.height = 288;
	const context = canvas.getContext("2d");
	if (!context) return;

	const image = await loadImage(source).catch(() => undefined);
	if (!image) return;

	let xOffset = 0,
		yOffset = 0;
	let xScaled = canvas.width,
		yScaled = canvas.height;
	if (image.width > image.height) {
		const ratio = image.height / image.width;
		yScaled = canvas.height * ratio;
		yOffset = (canvas.height - yScaled) / 2;
	} else if (image.width < image.height) {
		const ratio = image.width / image.height;
		xScaled = canvas.width * ratio;
		xOffset = (canvas.width - xScaled) / 2;
	}

	context.imageSmoothingQuality = "high";
	context.clearRect(0, 0, canvas.width, canvas.height);
	context.drawImage(image, xOffset, yOffset, xScaled, yScaled);

	return canvas.toDataURL();
}

/** Fit the visible artwork into a square with 10% margins on each side. */
export async function fitIconImage(source: string): Promise<string | undefined> {
	const image = await loadImage(source).catch(() => undefined);
	if (!image || !image.naturalWidth || !image.naturalHeight) return;

	const sampling = document.createElement("canvas");
	const factor = 768 / Math.max(image.naturalWidth, image.naturalHeight);
	sampling.width = Math.max(1, Math.round(image.naturalWidth * factor));
	sampling.height = Math.max(1, Math.round(image.naturalHeight * factor));
	const sample = sampling.getContext("2d", { willReadFrequently: true });
	if (!sample) return;
	sample.drawImage(image, 0, 0, sampling.width, sampling.height);

	const pixels = sample.getImageData(0, 0, sampling.width, sampling.height).data;
	let left = sampling.width;
	let top = sampling.height;
	let right = -1;
	let bottom = -1;
	for (let y = 0; y < sampling.height; y++) {
		for (let x = 0; x < sampling.width; x++) {
			if (pixels[(y * sampling.width + x) * 4 + 3] === 0) continue;
			left = Math.min(left, x);
			top = Math.min(top, y);
			right = Math.max(right, x);
			bottom = y;
		}
	}
	if (right < left) return;

	const output = document.createElement("canvas");
	output.width = output.height = 288;
	const context = output.getContext("2d");
	if (!context) return;
	const width = right - left + 1;
	const height = bottom - top + 1;
	const scale = (output.width * 0.8) / Math.max(width, height);
	const drawWidth = width * scale;
	const drawHeight = height * scale;
	context.imageSmoothingQuality = "high";
	context.drawImage(sampling, left, top, width, height, (output.width - drawWidth) / 2, (output.height - drawHeight) / 2, drawWidth, drawHeight);
	return output.toDataURL("image/png");
}
