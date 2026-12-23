import type { CrewMember, ModelOptions, PersonalityVersion, RoutineList, UserModels } from '$lib/adapters/api';
import type { MemberUses, OpenMember } from '$lib/settings/crew';
import type { ApiEvent } from './api';
import { read, send } from './connections';

// Settings › Crew's calls to the backend, as the person: who's on the crew and what each is doing,
// the models Nomi and Koda can work on (set through Models & providers' own actions), and the
// personality's versions, one of which can be brought back.

export type CrewData = { members: CrewMember[] | null; options: ModelOptions | null; models: UserModels | null; personality: PersonalityVersion[] | null };

export async function loadCrew(event: ApiEvent): Promise<CrewData> {
	const [agents, options, models, history] = await Promise.all([
		read<{ agents: CrewMember[] }>(event, '/api/agents'),
		read<ModelOptions>(event, '/api/llm/model-options'),
		read<UserModels>(event, '/api/llm/models'),
		read<{ versions: PersonalityVersion[] }>(event, '/api/personality/history'),
	]);
	return { members: agents?.agents ?? null, options, models, personality: history?.versions ?? null };
}

const member = (type: string) => `/api/agents/${encodeURIComponent(type)}`;

export async function openMember(event: ApiEvent, type: string | null): Promise<OpenMember | null> {
	if (!type) return null;
	const [uses, soul, routines] = await Promise.all([
		read<MemberUses>(event, `${member(type)}/uses`),
		read<{ text: string }>(event, `${member(type)}/soul`),
		read<RoutineList>(event, '/api/routines'),
	]);
	if (!uses) return null;
	return { type, uses, how: soul?.text ?? '', routines: routines?.routines.filter((one) => one.agent === type && one.status === 'active').length ?? 0 };
}

export const restorePersonality = (event: ApiEvent, version: number) => send<unknown>(event, '/api/personality/rollback', 'POST', { version });
export const changeMember = (event: ApiEvent, type: string, change: Record<string, string | boolean>) => send<unknown>(event, member(type), 'PUT', change);
export const setHow = (event: ApiEvent, type: string, text: string) => send<unknown>(event, `${member(type)}/soul`, 'PUT', { text });
export const setUse = (event: ApiEvent, type: string, use: { kind: string; key: string; on: boolean }) => send<MemberUses>(event, `${member(type)}/uses`, 'PUT', use);
export const removeMember = (event: ApiEvent, type: string) => send<void>(event, member(type), 'DELETE');
