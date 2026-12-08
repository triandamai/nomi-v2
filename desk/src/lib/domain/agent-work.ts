import type { BoardAutomationSettings, Issue, Settings } from './types';

export const AGENT_LIVE_MS = 2 * 60 * 60 * 1000;

export const AGENT_STATES = ['', 'working', 'review', 'blocked'] as const;

export function boardAutomation(settings: Pick<Settings, 'boardAutomation'> | null | undefined): BoardAutomationSettings {
	return {
		autoCreateUntrackedPr: settings?.boardAutomation?.autoCreateUntrackedPr ?? true,
		defaultProjectKey: settings?.boardAutomation?.defaultProjectKey || 'KAN',
		postShipLogOnMerge: settings?.boardAutomation?.postShipLogOnMerge ?? true,
	};
}

export function isAgentLive(issue: Pick<Issue, 'agentState' | 'agentUpdatedAt'>, now = Date.now()): boolean {
	if (issue.agentState !== 'working' || !issue.agentUpdatedAt) return false;
	return now - new Date(issue.agentUpdatedAt).getTime() < AGENT_LIVE_MS;
}

export function prNumberFromUrl(url: string): number | null {
	const m = /\/pull\/(\d+)/.exec(url);
	return m ? Number(m[1]) : null;
}

export function startWithAgentPrompt(issue: Pick<Issue, 'key' | 'title'>): string {
	return `Work on ${issue.key}: ${issue.title}. Claim it first with the Nomi Portal MCP tool nomi_start_task (issueKey "${issue.key}"), use the branch it returns, put "Closes ${issue.key}" in the PR body, and call nomi_link_pr once the PR is open.`;
}
