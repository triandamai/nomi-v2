import type { BuildMode } from '$lib/adapters/build';
import type { OwnFix } from '$lib/projects/asks';
import type { Restored } from './undo';
import type { WaitingMessages } from './waiting';

export type BuildContext = {
	mode: BuildMode;
	setMode: (mode: BuildMode) => void;
	openPage: (path: string) => void;
	waiting: WaitingMessages;
	mine: (messageId: string) => boolean;
	takeBack: (messageId: string) => Promise<boolean>;
	canChange: boolean;
	publish?: () => void;
	place: number | null;
	fixing: OwnFix | null;
	project: { id: string; name: string };
	restore?: (to: number) => Promise<Restored>;
	history: () => void;
	share?: () => void;
};
