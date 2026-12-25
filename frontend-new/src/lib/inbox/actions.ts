import { pageAction, type PageActionResult } from '$lib/pageAction';

export type InboxActionResult = PageActionResult;

export const inboxAction = (name: string, fields: Record<string, string> = {}, options: { keepalive?: boolean } = {}) => pageAction('/inbox', name, fields, options);
