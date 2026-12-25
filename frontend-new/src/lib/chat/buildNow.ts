import type { MessageItem } from '$lib/adapters/api';
import { m } from '$lib/paraglide/messages';

export const BUILDER = 'Koda';

type Chat = {
	buildable: boolean;
	working: boolean;
	crew: string[];
	messages: Pick<MessageItem, 'sender' | 'content_blocks'>[];
};

export function offersBuild({ buildable, working, crew, messages }: Chat): boolean {
	if (!buildable || working || !crew.includes(BUILDER)) return false;
	const asked = messages.findLastIndex((message) => message.sender === 'user');
	const answers = asked < 0 ? [] : messages.slice(asked + 1);
	const planWaits = answers.some((message) => message.content_blocks?.some((block) => block.kind === 'plan'));
	return answers.length > 0 && !planWaits;
}

export function buildNowText(answers = ''): string {
	return [`@${BUILDER} ${m.chat_build_now_message()}`, answers].filter(Boolean).join('\n');
}
