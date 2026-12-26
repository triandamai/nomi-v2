const ON_THIS_COMPUTER = ['localhost', '127.0.0.1', '[::1]'];
const ANSWERS_WITHIN_MS = 10_000;
const NO_ANSWER = 'Portal didn’t answer. Try again in a minute.';

const REFUSALS = {
	mismatch: 'That email and password don’t match.',
	off: 'This account is turned off. Ask an admin.',
	'first-password': 'Open Portal first and choose your own password.',
	'too-many': 'Too many tries. Wait 15 minutes and try again.',
};

export type Portal = { address: string; key: string };
export type PortalPerson = { email: string; name: string; role: 'admin' | 'member' };
export type SignInRefusal = { problem: string; isWrongPassword: boolean };

export function portalSettings(env: NodeJS.ProcessEnv | Record<string, string | undefined>): Portal | null {
	const [url, key] = [env.REFS_PORTAL_URL?.trim(), env.REFS_PORTAL_KEY?.trim()];
	if (!url && !key) return null;
	if (!url || !key) throw new Error('Set both REFS_PORTAL_URL and REFS_PORTAL_KEY, or neither.');
	const address = new URL('/api/sign-in/check', url);
	if (address.protocol !== 'https:' && !ON_THIS_COMPUTER.includes(address.hostname)) throw new Error('REFS_PORTAL_URL must start with https, because passwords are sent to it.');
	return { address: address.href, key };
}

export const usesPortal = () => portalSettings(process.env) !== null;

function personIn(answer: unknown, email: string): PortalPerson | null {
	const { person } = answer as { person?: Partial<PortalPerson> };
	if (person?.email !== email || typeof person.name !== 'string') return null;
	return person.role === 'admin' || person.role === 'member' ? { email, name: person.name, role: person.role } : null;
}

function refusalIn(answer: unknown): SignInRefusal | null {
	const { refused } = answer as { refused?: string };
	const [reason, problem] = Object.entries(REFUSALS).find(([reason]) => reason === refused) ?? [];
	return problem ? { problem, isWrongPassword: reason === 'mismatch' } : null;
}

export async function askPortal({ address, key }: Portal, email: string, password: string): Promise<{ person: PortalPerson } | SignInRefusal> {
	const noAnswer = { problem: NO_ANSWER, isWrongPassword: false };
	try {
		const response = await fetch(address, {
			method: 'POST',
			redirect: 'manual',
			headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' },
			body: JSON.stringify({ email, password }),
			signal: AbortSignal.timeout(ANSWERS_WITHIN_MS),
		});
		const answer: unknown = await response.json();
		const person = response.ok ? personIn(answer, email) : null;
		if (person) return { person };
		const refusal = refusalIn(answer);
		if (!refusal) console.error(`Portal gave no usable answer to a sign-in (${response.status}).`);
		return refusal ?? noAnswer;
	} catch (problem) {
		console.error('Portal could not be asked about a sign-in.', problem);
		return noAnswer;
	}
}
