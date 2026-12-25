import type { BuildMode } from '$lib/adapters/build';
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
};
