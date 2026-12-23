import { isRedirect, redirect } from '@sveltejs/kit';
import { env } from '$env/dynamic/public';
import { domainsFrom, landingUrl } from '$lib/domains';
import { SIGN_IN_PATH } from '$lib/server/api';
import { getMaintenance } from '$lib/server/maintenance';
import { getAccess, getPlatformStatus } from '$lib/server/platform';
import { loadShell } from '$lib/server/shell';
import { loadReleaseNotes } from '$lib/server/releaseNotes';
import { loadLegalStatus } from '$lib/server/legal';
import { loadOnboarding } from '$lib/server/onboarding';
import { looksLikePhone } from '$lib/phone';
import { takeRestored } from '$lib/server/session';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ locals, cookies, fetch, url, request, depends, untrack }) => {
	depends('app:shell');

	// Read without tracking: the shell doesn't reload on every navigation, only when invalidated.
	const here = untrack(() => url.pathname + url.search);
	const signIn = `${SIGN_IN_PATH}?redirect_to=${encodeURIComponent(here)}`;
	// A visitor at the bare front door gets the landing page (as nomi.build's old app does); anyone
	// signed out going somewhere in particular (a deep link, an email's /?from=…) signs in first.
	if (!locals.accessToken) {
		const isReferralRoot = url.pathname === '/' && url.searchParams.has('ref');
		if (here !== '/' && !isReferralRoot) {
			if (await getMaintenance(fetch)) redirect(307, '/maintenance');
			redirect(303, signIn);
		}
		const [maintenance, status] = await Promise.all([getMaintenance(fetch), getPlatformStatus(fetch, { fresh: true })]);
		if (maintenance) redirect(307, '/maintenance');
		const waitlistTarget = landingUrl(url, domainsFrom(env), '/waitlist');
		const target = status.beta === 'closed' || isReferralRoot ? `${waitlistTarget}${isReferralRoot ? url.search : ''}` : '/welcome';
		redirect(303, target);
	}

	try {
		const userAgent = request.headers.get('user-agent') ?? '';
		// The phone's own screens on the first paint (lib/phone.ts); the page then follows the width.
		// What the person owes of the Terms and Privacy Policy, for the consent gate: null (no gate)
		// when the backend can't say.
		const [maintenance, access, shell, releaseNotes, legal, onboarding] = await Promise.all([
			getMaintenance(fetch),
			getAccess({ fetch, cookies, locals }),
			loadShell({ fetch, cookies, locals, userAgent }),
			loadReleaseNotes(),
			loadLegalStatus({ fetch, cookies, locals }),
			loadOnboarding({ fetch, cookies, locals }),
		]);
		if (maintenance) redirect(307, '/maintenance');
		if (access?.playground) redirect(303, '/play');
		if (access?.blocked) redirect(303, '/beta-closed');
		if (onboarding?.needed) redirect(303, here === '/' ? '/first-run' : `/first-run?redirect_to=${encodeURIComponent(here)}`);
		return { ...shell, community: access?.community ?? null, releaseNotes, legal, restored: takeRestored(cookies), phone: looksLikePhone(userAgent, request.headers.get('sec-ch-ua-mobile')) };
	} catch (error) {
		// The sign-in couldn't be renewed: sign in again and come back to this page.
		if (isRedirect(error) && error.location === SIGN_IN_PATH) redirect(303, signIn);
		throw error;
	}
};
