import type { Attachment } from 'svelte/attachments';

class ToastPlace {
	bottom = $state<number | null>(null);
}

const GAP = 8;

export const toastPlace = new ToastPlace();

export const keepToastsAbove: Attachment<HTMLElement> = (dock) => {
	const place = () => {
		const at = dock.getBoundingClientRect();
		toastPlace.bottom = at.height > 0 ? Math.round(window.innerHeight - at.top) + GAP : null;
	};
	const sizes = new ResizeObserver(place);
	for (const element of [dock, dock.parentElement]) if (element) sizes.observe(element);
	window.addEventListener('resize', place);
	place();
	return () => {
		sizes.disconnect();
		window.removeEventListener('resize', place);
		toastPlace.bottom = null;
	};
};
