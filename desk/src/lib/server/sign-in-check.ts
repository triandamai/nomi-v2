import { isAllowedEmail, matchesDefault, normalizeEmail, verifyPassword } from './auth';
import { findAccount } from './repo';
import { clearFailures, emailDomain, recordFailure, tooManyAttempts } from './session';

type Refusal = 'mismatch' | 'off' | 'first-password' | 'too-many';
type CheckedPerson = { email: string; name: string; role: string };

export const REFUSAL_STATUS: Record<Refusal, number> = { mismatch: 401, off: 403, 'first-password': 403, 'too-many': 429 };

const NOBODYS_HASH = ['scrypt', Buffer.alloc(16).toString('base64'), Buffer.alloc(64).toString('base64')].join('$');

export async function checkSignIn(address: string, password: string): Promise<{ person: CheckedPerson } | { refused: Refusal }> {
	const email = normalizeEmail(address);
	if (!isAllowedEmail(email, emailDomain())) return { refused: 'mismatch' };
	if (tooManyAttempts(email)) return { refused: 'too-many' };
	recordFailure(email);
	const found = await findAccount(email);
	const hasOwnPassword = found && !found.mustReset;
	const matchesOwn = await verifyPassword(password, hasOwnPassword ? found.hash : NOBODYS_HASH);
	if (!(hasOwnPassword ? matchesOwn : matchesDefault(password))) return { refused: 'mismatch' };
	clearFailures(email);
	if (found?.disabled) return { refused: 'off' };
	if (!hasOwnPassword) return { refused: 'first-password' };
	const { name, role } = found.user;
	return { person: { email, name, role } };
}
