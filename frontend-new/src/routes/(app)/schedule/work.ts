import type { ScheduleEntry } from '$lib/adapters/api';
import type { CrewId } from '$lib/ds/agents/crew';
import type { CrewStatus } from '$lib/inbox/schedule';
import type { WorkEntryState } from '$lib/ui/blocks/WorkEntry.svelte';

export type Work = { id: string; key: string; name: string; time: string; state: WorkEntryState; status?: string; agent: CrewId; label: string; entry: ScheduleEntry };
export type Member = { agent: string; name: string; mascot: CrewId; status: CrewStatus; days: Map<string, Work[]> };
export type BoardProps = { members: Member[]; today: string; language: string; opened?: string; onopen: (work: Work) => void };
