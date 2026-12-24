import { m } from '$lib/paraglide/messages';

type Words = { en: string; id: string };
export type LibrarySkill = { slug: string; icon: string; title: Words; summary: Words; added: boolean };
export type OwnSkill = {
	id: string;
	name: string;
	description: string;
	enabled: boolean;
	origin: 'typed' | 'uploaded' | 'imported' | 'library' | 'nomi';
	source_url: string | null;
	updated_at: string;
};
export type OpenSkill = { key: string; html: string };

const SAID: Record<string, () => string> = {
	invalid_skill: m.skill_error_invalid,
	not_a_skill: m.skill_error_none,
	too_large: m.skill_error_large,
	fetch_failed: m.skill_error_fetch,
	private_address: m.skill_error_fetch,
	rate_limited: m.skill_error_busy,
	name_taken: m.skill_error_taken,
	too_many_skills: m.skill_error_full,
};

export const skillError = (code: string | undefined) => (code && SAID[code]?.()) || m.action_failed();

export const isLink = (text: string) => /^(https?:\/\/)?(www\.)?(github\.com|raw\.githubusercontent\.com|gist\.github\.com)\/\S+$/i.test(text.trim());

export const asLink = (text: string) => (/^https?:\/\//i.test(text.trim()) ? text.trim() : `https://${text.trim()}`);

export const plainName = (name: string) => name.charAt(0).toUpperCase() + name.slice(1).replaceAll('-', ' ');

export const withoutFrontmatter = (text: string) => text.replace(/^---\n[\s\S]*?\n---\n+/, '').trim().replace(/^# .*\n+/, '');

export function skillTitle(skill: Pick<OwnSkill, 'name' | 'origin'>, library: LibrarySkill[], language: 'en' | 'id'): string {
	const seed = skill.origin === 'library' && library.find((one) => one.slug === skill.name);
	return seed ? seed.title[language] : plainName(skill.name);
}

export function skillSummary(skill: Pick<OwnSkill, 'name' | 'origin' | 'description'>, library: LibrarySkill[], language: 'en' | 'id'): string {
	const seed = skill.origin === 'library' && library.find((one) => one.slug === skill.name);
	return seed ? seed.summary[language] : skill.description;
}
