export type Context = {
	device: string;
	profile: string;
	page: number;
	folder?: number;
	controller: string;
	position: number;
};

export type ParsedActionContext = Context & {
	index: number;
};

export function formatActionContext(context: Context, index = 0): string {
	const page = context.folder === undefined ? context.page : `f${context.folder}-${context.page}`;
	return `${context.device}.${context.profile}.${page}.${context.controller}.${context.position}.${index}`;
}

export function parseActionContext(raw: string): ParsedActionContext {
	const parts = raw.split(".");
	const index = parseInt(parts[parts.length - 1], 10);
	const position = parseInt(parts[parts.length - 2], 10);
	const controller = parts[parts.length - 3];
	if (parts.length >= 6) {
		const token = parts[parts.length - 4];
		const folderPage = /^f(\d+)-(\d+)$/.exec(token);
		const page = Number(folderPage?.[2] ?? token);
		const device = parts[0];
		const profile = parts.slice(1, parts.length - 4).join(".");
		return { device, profile, page, folder: folderPage ? Number(folderPage[1]) : undefined, controller, position, index };
	}
	return {
		device: parts[0],
		profile: parts[1],
		page: 0,
		controller,
		position,
		index,
	};
}
