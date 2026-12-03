export type HLS = { hue: number; lightness: number; saturation: number };

export const defaultIconColour = "#FFFFFF";

// Pure white and black followed by the Open Color families.
export const palette = [
	{ key: "basic", shades: [defaultIconColour, "#000000"] },
	{ key: "gray", shades: "F8F9FA F1F3F5 E9ECEF DEE2E6 CED4DA ADB5BD 868E96 495057 343A40 212529".split(" ").map((hex) => "#" + hex) },
	{ key: "red", shades: "FFF5F5 FFE3E3 FFC9C9 FFA8A8 FF8787 FF6B6B FA5252 F03E3E E03131 C92A2A".split(" ").map((hex) => "#" + hex) },
	{ key: "pink", shades: "FFF0F6 FFDEEB FCC2D7 FAA2C1 F783AC F06595 E64980 D6336C C2255C A61E4D".split(" ").map((hex) => "#" + hex) },
	{ key: "grape", shades: "F8F0FC F3D9FA EEBEFA E599F7 DA77F2 CC5DE8 BE4BDB AE3EC9 9C36B5 862E9C".split(" ").map((hex) => "#" + hex) },
	{ key: "violet", shades: "F3F0FF E5DBFF D0BFFF B197FC 9775FA 845EF7 7950F2 7048E8 6741D9 5F3DC4".split(" ").map((hex) => "#" + hex) },
	{ key: "indigo", shades: "EDF2FF DBE4FF BAC8FF 91A7FF 748FFC 5C7CFA 4C6EF5 4263EB 3B5BDB 364FC7".split(" ").map((hex) => "#" + hex) },
	{ key: "blue", shades: "E7F5FF D0EBFF A5D8FF 74C0FC 4DABF7 339AF0 228BE6 1C7ED6 1B6EC2 1864AB".split(" ").map((hex) => "#" + hex) },
	{ key: "cyan", shades: "E3FAFC C5F6FA 99E9F2 66D9E8 3BC9DB 22B8CF 15AABF 1098AD 0C8599 0B7285".split(" ").map((hex) => "#" + hex) },
	{ key: "teal", shades: "E6FCF5 C3FAE8 96F2D7 63E6BE 38D9A9 20C997 12B886 0CA678 099268 087F5B".split(" ").map((hex) => "#" + hex) },
	{ key: "green", shades: "EBFBEE D3F9D8 B2F2BB 8CE99A 69DB7C 51CF66 40C057 37B24D 2B8A3E 237032".split(" ").map((hex) => "#" + hex) },
	{ key: "lime", shades: "F4FCE3 E9FAC8 D8F5A0 C0EB75 A9E34B 94D82D 82C91E 74B816 66A80F 5C940D".split(" ").map((hex) => "#" + hex) },
	{ key: "yellow", shades: "FFF9DB FFF3BF FFEC99 FFE066 FFD43B FCC419 FAB005 F59F00 F08C00 E67700".split(" ").map((hex) => "#" + hex) },
	{ key: "orange", shades: "FFF4E6 FFE8CC FFD8A8 FFC078 FFA94D FF922B FD7E14 F76707 E8590C D9480F".split(" ").map((hex) => "#" + hex) },
];

export function normalizeHex(value: string): string | null {
	const hex = value.trim().replace(/^#/, "");
	if (/^[0-9a-f]{3}$/i.test(hex)) return "#" + [...hex.toUpperCase()].map((digit) => digit.repeat(2)).join("");
	return /^[0-9a-f]{6}$/i.test(hex) ? "#" + hex.toUpperCase() : null;
}

export function hexToHls(hex: string, previousHue = 0): HLS {
	const rgb = parseInt(hex.slice(1), 16);
	const red = (rgb >> 16) / 255;
	const green = ((rgb >> 8) & 255) / 255;
	const blue = (rgb & 255) / 255;
	const max = Math.max(red, green, blue);
	const min = Math.min(red, green, blue);
	const span = max - min;
	const lightness = (max + min) / 2;
	if (span === 0) return { hue: previousHue, lightness: lightness * 100, saturation: 0 };
	const hue = max === red ? (green - blue) / span : max === green ? (blue - red) / span + 2 : (red - green) / span + 4;
	return { hue: (hue * 60 + 360) % 360, lightness: lightness * 100, saturation: (span / (1 - Math.abs(2 * lightness - 1))) * 100 };
}

export function hlsToHex({ hue, lightness, saturation }: HLS): string {
	const normalizedHue = ((hue % 360) + 360) % 360;
	const l = Math.max(0, Math.min(100, lightness)) / 100;
	const s = Math.max(0, Math.min(100, saturation)) / 100;
	const chroma = (1 - Math.abs(2 * l - 1)) * s;
	const secondary = chroma * (1 - Math.abs(((normalizedHue / 60) % 2) - 1));
	const match = l - chroma / 2;
	const sectors = [
		[chroma, secondary, 0],
		[secondary, chroma, 0],
		[0, chroma, secondary],
		[0, secondary, chroma],
		[secondary, 0, chroma],
		[chroma, 0, secondary],
	];
	return (
		"#" +
		sectors[Math.floor(normalizedHue / 60)]
			.map((channel) =>
				Math.round((channel + match) * 255)
					.toString(16)
					.padStart(2, "0"),
			)
			.join("")
			.toUpperCase()
	);
}
