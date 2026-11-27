import type { ActionInstance } from "./ActionInstance.ts";

export type Page = {
		name?: string;
		keys: (ActionInstance | null)[];
		sliders: (ActionInstance | null)[];
		infobars: (ActionInstance | null)[];
	};

export type Profile = {
	id: string;
	pages: Page[];
};
