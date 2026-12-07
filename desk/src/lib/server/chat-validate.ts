import { z } from 'zod';

const fileKindEnum = z.enum(['gdoc', 'gsheet', 'gslide', 'gfolder', 'pdf', 'image', 'figma', 'github', 'wiki', 'file', 'link']);

export const createChannelSchema = z.object({
	name: z.string().trim().min(1, 'Channel name is required.').max(64),
	topic: z.string().trim().max(240).optional().default(''),
	description: z.string().trim().max(1000).optional().default(''),
	kind: z.enum(['public', 'private']).optional().default('public'),
	projectId: z.number().int().positive().nullable().optional().default(null),
	teamId: z.number().int().positive().nullable().optional().default(null),
	memberIds: z.array(z.number().int().positive()).max(100).optional().default([]),
});

export const updateChannelSchema = z.object({
	name: z.string().trim().min(1).max(64).optional(),
	topic: z.string().trim().max(240).optional(),
	description: z.string().trim().max(1000).optional(),
	archived: z.boolean().optional(),
});

export const createDmSchema = z.object({
	memberIds: z.array(z.number().int().positive()).min(1, 'Select at least one team member.').max(12),
});

export const channelPrefsSchema = z.object({
	starred: z.boolean().optional(),
	notifyLevel: z.enum(['all', 'mentions', 'muted']).optional(),
	lastReadMessageId: z.number().int().nonnegative().optional(),
});

export const messageAttachmentInputSchema = z.object({
	mediaId: z.number().int().positive().nullable().optional().default(null),
	projectFileId: z.number().int().positive().nullable().optional().default(null),
	title: z.string().trim().min(1).max(240),
	url: z.string().trim().min(1).max(2000),
	mimeType: z.string().trim().max(160).optional().default(''),
	fileKind: fileKindEnum.optional().default('file'),
	sizeBytes: z.number().int().nonnegative().nullable().optional().default(null),
	width: z.number().int().positive().nullable().optional().default(null),
	height: z.number().int().positive().nullable().optional().default(null),
	driveFileId: z.string().trim().max(200).nullable().optional().default(null),
});

export const createMessageSchema = z
	.object({
		body: z.string().max(12000).optional().default(''),
		parentId: z.number().int().positive().nullable().optional().default(null),
		alsoSentToChannel: z.boolean().optional().default(false),
		attachments: z.array(messageAttachmentInputSchema).max(10).optional().default([]),
		clientId: z.string().max(80).optional(),
	})
	.refine((v) => v.body.trim().length > 0 || v.attachments.length > 0, {
		message: 'Write a message or attach a file.',
		path: ['body'],
	});

export const updateMessageSchema = z.object({
	body: z.string().trim().min(1).max(12000).optional(),
	pinned: z.boolean().optional(),
});

export const toggleReactionSchema = z.object({
	emoji: z.string().trim().min(1).max(16),
});

export const createIssueFromMessageSchema = z.object({
	projectId: z.number().int().positive('Select a project.'),
	title: z.string().trim().min(1, 'Issue title is required.').max(200),
	description: z.string().max(16000).optional(),
	priority: z.enum(['urgent', 'high', 'medium', 'low']).optional().default('medium'),
	type: z.enum(['epic', 'task', 'subtask']).optional().default('task'),
	assigneeId: z.number().int().positive().nullable().optional().default(null),
});

export function zodErrors(err: z.ZodError): Record<string, string> {
	const out: Record<string, string> = {};
	for (const issue of err.issues) {
		const k = issue.path.join('.') || 'form';
		if (!out[k]) out[k] = issue.message;
	}
	return out;
}
