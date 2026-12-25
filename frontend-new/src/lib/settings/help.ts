import { m } from '$lib/paraglide/messages';

export const HELP_KINDS = ['question', 'problem', 'abuse'] as const;
export type HelpKind = (typeof HELP_KINDS)[number];
export type HelpStatus = 'open' | 'answered' | 'closed';
export type HelpMessage = { id: string; from_team: boolean; body: string; created_at: string };
export type HelpThread = { id: string; kind: HelpKind; status: HelpStatus; created_at: string; updated_at: string; messages: HelpMessage[]; project?: { id: string; name: string } | null; from?: { name: string | null; email: string | null } };

export const HELP_MOST_CHARS = 4000;

export const isHelpKind = (value: string): value is HelpKind => (HELP_KINDS as readonly string[]).includes(value);
export const helpKind = (kind: HelpKind) => ({ question: m.help_kind_question(), problem: m.help_kind_problem(), abuse: m.help_kind_abuse() })[kind];
export const helpStatus = (status: HelpStatus) => ({ open: m.help_status_open(), answered: m.help_status_answered(), closed: m.help_status_closed() })[status];
export const helpError = (status: number) => (status === 429 ? m.help_error_many() : status === 400 ? m.help_error_length() : m.help_error());
