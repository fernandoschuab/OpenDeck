import type { ActionInstance } from "./ActionInstance.ts";
import type { Context } from "./Context.ts";

export type Page = {
	id?: number;
	name?: string;
	keys: (ActionInstance | null)[];
	sliders: (ActionInstance | null)[];
	infobars: (ActionInstance | null)[];
};

export type Folder = {
	name: string;
	pages: Page[];
};

export type Profile = {
	id: string;
	pages: Page[];
	folders: Record<number, Folder>;
};

export type PageSelection = {
	profile: string;
	device: string;
	folder: number | null;
	page: number;
	contents?: Page;
};

export function pagesIn(profile: Profile, folder?: number | null): Page[] {
	return folder == null ? profile.pages : (profile.folders[folder]?.pages ?? []);
}

export function pageAt(profile: Profile, context: Pick<Context, "folder" | "page">): Page | undefined {
	const pages = pagesIn(profile, context.folder);
	return context.folder === undefined ? pages[context.page] : pages.find((page) => page.id === context.page);
}

export const FOLDER_ACTION = "opendeck.openfolder";

export type InstanceEdit = {
	instance: ActionInstance;
	folder: { id: number; folder: Folder } | null;
};

export function folderIdOf(action: ActionInstance | null | undefined): number | undefined {
	const id = action?.settings?.folder;
	return action?.action.uuid === FOLDER_ACTION && Number.isInteger(id) && id >= 0 && id <= 0xffffffff ? id : undefined;
}

export function unlinkedFolders(profile: Profile): [number, Folder][] {
	const linked = new Set(profile.pages.flatMap((page) => page.keys.map(folderIdOf)));
	return Object.entries(profile.folders)
		.map(([id, folder]): [number, Folder] => [Number(id), folder])
		.filter(([id]) => !linked.has(id))
		.sort((a, b) => a[1].name.localeCompare(b[1].name));
}

export function foldersRemovedWithKeys(profile: Profile, keys: (ActionInstance | null)[]): number[] {
	const removed = new Set(keys);
	const surviving = new Set(profile.pages.flatMap((page) => page.keys.filter((key) => !removed.has(key)).map(folderIdOf)));
	return [...new Set(keys.map(folderIdOf))].filter((id): id is number => id !== undefined && !!profile.folders[id] && !surviving.has(id));
}

export function pageHasActions(page: Page): boolean {
	return page.keys.some(Boolean) || page.sliders.some(Boolean) || page.infobars.some(Boolean);
}
