import type postgres from 'postgres';
import { labelProblem, noteProblem, type PictureNote } from '../lib/ref-labels.ts';
import { sql } from './db.ts';
import { WrongRow } from './wrong-row.ts';

export type SavedNote = PictureNote & { id: string };
export type NotesResult = { written: number; kept: number; unknown: number };

function checkNotes(notes: readonly SavedNote[]): void {
	for (const note of notes) {
		const problem = labelProblem({ uses: note.uses }) ?? noteProblem(note);
		if (problem) throw new WrongRow(`${note.id}: ${problem}`);
	}
}

export async function importNotes(db: postgres.Sql, notes: readonly SavedNote[]): Promise<NotesResult> {
	checkNotes(notes);
	return db.begin(async (tx) => {
		const result: NotesResult = { written: 0, kept: 0, unknown: 0 };
		const known = new Map((await tx<{ id: string; corrected: boolean }[]>`SELECT id, note_edited_at IS NOT NULL AS corrected FROM refs FOR UPDATE`).map(({ id, corrected }) => [id, corrected]));
		for (const { id, uses, readable, note } of notes) {
			const corrected = known.get(id);
			if (corrected === false) await tx`UPDATE refs SET ${tx({ uses, readable, note })} WHERE id = ${id}`;
			result[corrected === undefined ? 'unknown' : corrected ? 'kept' : 'written'] += 1;
		}
		return result;
	});
}

export type AgentNote = SavedNote & { title: string; kind: string; folder: string; subject: string; character: string; styles: string[]; topics: string[]; skip: string; palette: string[]; level: number; look: string };

export async function notesForAgents(): Promise<AgentNote[]> {
	return [
		...(await sql()<AgentNote[]>`
			SELECT id, title, kind, folder, subject, character, styles, topics, uses, readable, note, skip, palette, level, look
			FROM refs WHERE state = 'live' AND readable IN ('yes', 'partly') AND note <> '' ORDER BY id`),
	];
}
