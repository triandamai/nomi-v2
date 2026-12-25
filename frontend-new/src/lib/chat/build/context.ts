import type { WaitingMessages } from './waiting';

export type BuildContext = {
	openPage: (path: string) => void;
	waiting: WaitingMessages;
	mine: (messageId: string) => boolean;
	takeBack: (messageId: string) => Promise<boolean>;
};
