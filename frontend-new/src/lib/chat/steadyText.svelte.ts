const TICK_MS = 40;
const CATCH_UP = 0.12;
const LONGEST_WORD = 24;

export function advance(shown: string, target: string): string {
	const from = target.startsWith(shown) ? shown.length : 0;
	const left = target.length - from;
	const atLeast = Math.ceil(left * CATCH_UP);
	const nextGap = target.slice(from + atLeast).search(/\s/);
	let to = from + atLeast + (nextGap >= 0 && nextGap < LONGEST_WORD ? nextGap + 1 : nextGap < 0 && left - atLeast < LONGEST_WORD ? left - atLeast : 0);
	const splitsPair = /[\uD800-\uDBFF]/.test(target[to - 1] ?? '') && to < target.length;
	if (splitsPair) to += 1;
	return target.slice(0, to);
}

export function steadyText(source: () => string, ended: () => boolean): { readonly shown: string } {
	let shown = $state(source());
	const calm = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
	const waits = $derived(!calm && !ended() && source() !== '' && shown !== source());

	$effect(() => {
		if (!waits) return;
		const timer = setInterval(() => (shown = advance(shown, source())), TICK_MS);
		return () => clearInterval(timer);
	});

	return {
		get shown() {
			const text = source();
			if (calm || ended() || text === '') return text;
			return text.startsWith(shown) ? shown : '';
		},
	};
}
