import { getContext, setContext } from 'svelte';

export type ShellPage = {
	readonly streaming: boolean;
	readonly onNewChat: (() => void) | undefined;
	drawerOpen: boolean;
	searchOpen: boolean;
};

export class ShellHost {
	#page = $state.raw<ShellPage | null>(null);
	#own = $state({ drawerOpen: false, searchOpen: false });

	get streaming() {
		return this.#page?.streaming ?? false;
	}

	get onNewChat() {
		return this.#page?.onNewChat;
	}

	get drawerOpen() {
		return (this.#page ?? this.#own).drawerOpen;
	}

	set drawerOpen(open: boolean) {
		(this.#page ?? this.#own).drawerOpen = open;
	}

	get searchOpen() {
		return (this.#page ?? this.#own).searchOpen;
	}

	set searchOpen(open: boolean) {
		(this.#page ?? this.#own).searchOpen = open;
	}

	attach(page: ShellPage): () => void {
		this.#own = { drawerOpen: false, searchOpen: false };
		this.#page = page;
		return () => {
			if (this.#page === page) this.#page = null;
		};
	}
}

const KEY = Symbol('nomi:shell-host');

export const setShellHost = (host: ShellHost): ShellHost => setContext(KEY, host);
export const getShellHost = (): ShellHost | null => getContext<ShellHost | undefined>(KEY) ?? null;
