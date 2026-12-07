import { describe, expect, it } from 'vitest';
import {
	channelDisplayName,
	dmKeyFor,
	extractIssueKeys,
	extractMentions,
	extractUrls,
	formatChatDateLabel,
	messageSnippet,
	parseChatSearchQuery,
	slugifyChannel,
} from './chat';

describe('chat domain helpers', () => {
	it('slugifies channel names cleanly', () => {
		expect(slugifyChannel('#Design Feedback!')).toBe('design-feedback');
		expect(slugifyChannel('  KAN · Nomi Build  ')).toBe('kan-nomi-build');
	});

	it('produces canonical DM keys regardless of member order', () => {
		expect(dmKeyFor([5, 2])).toBe('2:5');
		expect(dmKeyFor([2, 5, 2])).toBe('2:5');
		expect(dmKeyFor([3])).toBe('self:3');
		expect(dmKeyFor([7, 1, 4])).toBe('1:4:7');
	});

	it('extracts unique issue keys, mentions, and URLs', () => {
		expect(extractIssueKeys('Check KAN-44 and GTM-12 plus KAN-44 again')).toEqual(['KAN-44', 'GTM-12']);
		const members = [
			{ id: 1, name: 'Mario' },
			{ id: 2, name: 'Trian Damai' },
		];
		expect(extractMentions('Hey @mario and @trian, @channel please review!', members)).toEqual({
			memberIds: [1, 2],
			mentionChannel: true,
		});
		expect(extractUrls('See https://nomi.build/docs, and http://localhost:4182/chat.')).toEqual([
			'https://nomi.build/docs',
			'http://localhost:4182/chat',
		]);
	});

	it('parses Slack-style search operators', () => {
		expect(parseChatSearchQuery('in:#kan-nomi-build from:@mario has:file has:link DOKU webhook')).toEqual({
			text: 'DOKU webhook',
			inChannel: 'kan-nomi-build',
			fromMember: 'mario',
			hasFile: true,
			hasLink: true,
		});
	});

	it('formats DM display names, date labels, and snippets', () => {
		const members = [
			{ id: 1, name: 'Mario' },
			{ id: 2, name: 'Trian' },
			{ id: 3, name: 'Brama' },
		];
		expect(channelDisplayName({ kind: 'dm', name: '', memberIds: [1, 2] }, members, 1)).toBe('Trian');
		expect(channelDisplayName({ kind: 'dm', name: '', memberIds: [1] }, members, 1)).toBe('Mario (you)');
		expect(channelDisplayName({ kind: 'group_dm', name: '', memberIds: [1, 2, 3] }, members, 1)).toBe('Trian, Brama');
		expect(formatChatDateLabel('2026-12-07', '2026-12-07')).toBe('Today');
		expect(formatChatDateLabel('2026-12-06', '2026-12-07')).toBe('Yesterday');
		expect(messageSnippet('**Shipped** `KAN-44` to staging!')).toBe('Shipped KAN-44 to staging!');
		expect(messageSnippet('', 2)).toBe('Shared 2 attachments');
	});
});
