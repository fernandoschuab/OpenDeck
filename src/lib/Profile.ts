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
};

export function pagesIn(profile: Profile, folder?: number | null): Page[] {
	return folder == null ? profile.pages : (profile.folders[folder]?.pages ?? []);
}

export function pageAt(profile: Profile, context: Pick<Context, "folder" | "page">): Page | undefined {
	const pages = pagesIn(profile, context.folder);
	return context.folder === undefined ? pages[context.page] : pages.find((page) => page.id === context.page);
}
