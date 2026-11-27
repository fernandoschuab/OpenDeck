# Data Delta: Interface Visual e Sincronização Multipágina

> Identificador: `003-multipage-frontend-ui`
> Data: `2026-11-27`

## 1. `src/lib/Context.ts`

```ts
export type Context = {
	device: string;
	profile: string;
	page: number;
	controller: string;
	position: number;
};

export type ParsedActionContext = Context & {
	index: number;
};

export function formatActionContext(context: Context, index = 0): string {
	return `${context.device}.${context.profile}.${context.page}.${context.controller}.${context.position}.${index}`;
}

export function parseActionContext(raw: string): ParsedActionContext {
	const parts = raw.split(".");
	const index = parseInt(parts[parts.length - 1], 10);
	const position = parseInt(parts[parts.length - 2], 10);
	const controller = parts[parts.length - 3];
	if (parts.length >= 6) {
		const page = parseInt(parts[parts.length - 4], 10);
		const device = parts[0];
		const profile = parts.slice(1, parts.length - 4).join(".");
		return { device, profile, page, controller, position, index };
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
```

## 2. `src/lib/Profile.ts`

```ts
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
```

## 3. Comando auxiliar para configurações de ações nativas (`src-tauri/src/events/frontend/instances.rs`)

- `set_instance_settings(context: ActionContext, settings: serde_json::Value) -> Result<(), Error>`: grava `instance.settings = settings` e chama `save_profile_now(&context.device, &mut locks)` para suportar o seletor nativo de `opendeck.gotopage` (e futuras ações internas configuráveis).
