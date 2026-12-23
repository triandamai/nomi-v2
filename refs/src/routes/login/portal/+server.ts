import { redirect } from '@sveltejs/kit';
import { leaveForPortal, portalSettings } from '$server/portal-sign-in';
import { safeNext } from '$server/sign-in-guard';
import { rememberTrip } from '$server/trip-cookie';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = ({ url, cookies }) => {
	const portal = portalSettings(process.env);
	if (!portal) redirect(303, '/login');
	const { address, trip } = leaveForPortal(portal, url.origin, safeNext(url.searchParams.get('next')));
	rememberTrip(cookies, trip);
	redirect(303, address);
};
