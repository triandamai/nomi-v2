import { getContext, setContext } from 'svelte';

export type AccountContext = {
	chooseWorkspace: (id: string) => Promise<void> | void;
	signOut: () => void;
};

const KEY = Symbol('nomi-account-context');

export const setAccountContext = (account: AccountContext) => setContext(KEY, account);
export const getAccountContext = (): AccountContext | undefined => getContext<AccountContext | undefined>(KEY);
