import type postgres from 'postgres';
import { WrongRow } from './wrong-row.ts';

export type Level = { id: string; level: number; look?: string };
export type LevelsResult = { written: number; unknown: number };

const STRONGEST = 3;

function levelProblem({ level, look }: Level): string | null {
	if (!Number.isInteger(level) || level < 1 || level > STRONGEST) return `${level} is not a level. Choose 1, 2 or 3.`;
	return level === STRONGEST && !look?.trim() ? 'A strong design needs a line that says what makes it strong.' : null;
}

export async function importLevels(db: postgres.Sql, levels: readonly Level[]): Promise<LevelsResult> {
	for (const level of levels) {
		const problem = levelProblem(level);
		if (problem) throw new WrongRow(`${level.id}: ${problem}`);
	}
	return db.begin(async (tx) => {
		let written = 0;
		for (const { id, level, look = '' } of levels) {
			written += (await tx`UPDATE refs SET level = ${level}, look = ${look.trim()} WHERE id = ${id}`).count;
		}
		return { written, unknown: levels.length - written };
	});
}
