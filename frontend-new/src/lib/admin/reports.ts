import { m } from '$lib/paraglide/messages';
import type { AppReport, ReportReason } from './api';

export type ReportedApp = { share: string; projectId: string; project: string; open: boolean; count: number; last: string; reasons: ReportReason[] };

export function reportedApps(reports: AppReport[]): ReportedApp[] {
	const apps = new Map<string, ReportedApp>();
	for (const { share_id: share, project_id: projectId, project, open, reason, created_at: last } of reports) {
		const app = apps.get(share);
		if (!app) apps.set(share, { share, projectId, project, open, count: 1, last, reasons: [reason] });
		else apps.set(share, { ...app, count: app.count + 1, reasons: app.reasons.includes(reason) ? app.reasons : [...app.reasons, reason] });
	}
	return [...apps.values()].sort((a, b) => Number(b.open) - Number(a.open));
}

const REASONS: Record<ReportReason, () => string> = {
	spam: () => m.admin_reported_spam(),
	abuse: () => m.admin_reported_abuse(),
	personal_info: () => m.admin_reported_personal_info(),
	illegal: () => m.admin_reported_illegal(),
	other: () => m.admin_reported_other(),
};
export const reasonLabel = (reason: ReportReason): string => REASONS[reason]();
