import './iconMotion.css';

const PRESSABLE = 'a, button, summary, label, [role="button"], [role="menuitem"], [role="option"], [role="radio"], [role="tab"]';
const UNAVAILABLE = ':disabled, [aria-disabled="true"]';

const REST_MS = 1_000;

const calm = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;

function pressableOf(target: EventTarget | null): Element | null {
	const pressable = target instanceof Element ? target.closest(PRESSABLE) : null;
	return pressable?.matches(UNAVAILABLE) ? null : pressable;
}

function tell(pressable: Element, what: 'iconplay' | 'iconrest'): void {
	for (const icon of pressable.querySelectorAll('svg.lucide')) {
		if (icon.closest(PRESSABLE) === pressable) icon.dispatchEvent(new CustomEvent(what));
	}
}

function playOnce(pressable: Element | null): void {
	if (!pressable || calm()) return;
	tell(pressable, 'iconplay');
	setTimeout(() => tell(pressable, 'iconrest'), REST_MS);
}

export function playIcons(root: Document): () => void {
	const controller = new AbortController();
	const { signal } = controller;
	const crossed = (event: PointerEvent) => {
		if (event.pointerType !== 'mouse') return null;
		const pressable = pressableOf(event.target);
		return pressable?.contains(event.relatedTarget as Node | null) ? null : pressable;
	};
	root.addEventListener(
		'pointerover',
		(event) => {
			const pressable = crossed(event);
			if (pressable && !calm()) tell(pressable, 'iconplay');
		},
		{ signal },
	);
	root.addEventListener(
		'pointerout',
		(event) => {
			const pressable = crossed(event);
			if (pressable) tell(pressable, 'iconrest');
		},
		{ signal },
	);
	root.addEventListener('pointerup', (event) => event.pointerType !== 'mouse' && playOnce(pressableOf(event.target)), { signal });
	root.addEventListener('focusin', (event) => event.target instanceof Element && event.target.matches(':focus-visible') && playOnce(pressableOf(event.target)), { signal });
	return () => controller.abort();
}
