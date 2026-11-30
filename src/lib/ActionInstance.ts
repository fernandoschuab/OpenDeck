import type { Action } from "./Action.ts";
import type { ActionState } from "./ActionState.ts";

export type ActionInstance = {
	action: Action;
	context: string;
	states: ActionState[];
	current_state: number;
	settings: any;
	close_app_on_hold?: boolean;
	show_app_running?: boolean;
	children: ActionInstance[] | null;
};
