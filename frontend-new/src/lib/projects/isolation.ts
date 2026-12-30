type Page = { isolated: boolean; store: Pick<Storage, 'getItem' | 'setItem' | 'removeItem'>; reload: () => void };

const thisPage = (): Page => ({ isolated: window.crossOriginIsolated, store: sessionStorage, reload: () => location.reload() });

export function loadsAgainIsolated(projectId: string, { isolated, store, reload }: Page = thisPage()): boolean {
	const tried = `nomi:isolated:${projectId}`;
	if (isolated) {
		store.removeItem(tried);
		return false;
	}
	if (store.getItem(tried)) return false;
	store.setItem(tried, '1');
	reload();
	return true;
}

export function loadsAgainShared(projectId: string, { isolated, store, reload }: Page = thisPage()): boolean {
	const tried = `nomi:shared:${projectId}`;
	if (!isolated) {
		store.removeItem(tried);
		return false;
	}
	if (store.getItem(tried)) return false;
	store.setItem(tried, '1');
	reload();
	return true;
}

type Leaving = { type: string; to: { url: URL } | null; willUnload: boolean; cancel: () => void };

export function leavesByFullLoad(navigation: Leaving, here: string, { isolated, go }: { isolated: boolean; go: (href: string) => void } = { isolated: window.crossOriginIsolated, go: (href) => location.assign(href) }): boolean {
	const to = navigation.to?.url;
	if (!isolated || navigation.willUnload || navigation.type === 'popstate' || !to || to.pathname === here) return false;
	navigation.cancel();
	go(to.href);
	return true;
}
