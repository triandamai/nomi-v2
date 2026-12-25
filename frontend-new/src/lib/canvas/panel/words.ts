import { m } from '$lib/paraglide/messages';
import { ROLES, type Role, type Theme } from '../theme';

const ROLE_WORDS: Record<Role, () => string> = {
	primary: m.canvas_role_primary,
	background: m.canvas_role_background,
	foreground: m.canvas_role_foreground,
	secondary: m.canvas_role_secondary,
	card: m.canvas_role_card,
	border: m.canvas_role_border,
};

export const roleWord = (role: Role): string => ROLE_WORDS[role]();

export function colourWord(theme: Pick<Theme, 'names'> | null, name: string): string {
	const role = ROLES.find((one) => theme?.names[one] === name);
	return role ? roleWord(role) : name.replaceAll('-', ' ');
}
