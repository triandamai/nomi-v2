import { redirect } from '@sveltejs/kit';
import { portalSettings, returnFromPortal } from '$server/portal-sign-in';
import { openSession } from '$server/session-cookie';
import { safeNext } from '$server/sign-in-guard';
import { takeTrip } from '$server/trip-cookie';
import type { RequestHandler } from './$types';

const PORTAL_SESSION_DAYS = 7;

export const GET: RequestHandler = async ({ url, cookies }) => {
	const trip = takeTrip(cookies);
	const portal = portalSettings(process.env);
	if (!portal) redirect(303, '/login');
	const answer = await returnFromPortal(portal, url.origin, url.searchParams, trip);
	if ('refused' in answer) redirect(303, `/login?portal=${answer.refused}`);
	await openSession(cookies, answer.person.id, PORTAL_SESSION_DAYS);
	redirect(303, safeNext(trip?.next ?? null));
};
