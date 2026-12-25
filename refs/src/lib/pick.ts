import type { RefCard } from '$server/search';

export type Pick = {
	has: (id: string) => boolean;
	toggle: (ref: RefCard) => void;
	grab?: (event: PointerEvent, ref: RefCard) => void;
};
