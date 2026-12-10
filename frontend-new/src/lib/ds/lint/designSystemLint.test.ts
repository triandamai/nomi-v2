import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { collectSvelteFiles, findIndexSyncProblems, findStructuralProblems } from './designSystemLint';

const dsDir = fileURLToPath(new URL('..', import.meta.url));
const indexPath = join(dsDir, 'INDEX.md');

describe('design system v3 structural lint', () => {
	it('keeps INDEX.md in sync with every indexed and v3 component file', () => {
		expect(findIndexSyncProblems(dsDir, indexPath)).toEqual([]);
	});

	it('enforces one-way imports, primitive contracts, and form accessibility across ds/', () => {
		const files = collectSvelteFiles(dsDir);
		const problems = files.flatMap((file) => {
			const source = readFileSync(join(dsDir, file), 'utf8');
			return findStructuralProblems(file, source).map((problem) => `${file}: ${problem}`);
		});
		expect(problems).toEqual([]);
	});

	it('catches upward imports, open variants, boolean look props, and bad primitive names', () => {
		expect(findStructuralProblems('primitives/PricingCardPro.svelte', '')).toEqual([
			expect.stringContaining('primitive-naming'),
		]);
		expect(
			findStructuralProblems(
				'primitives/Button.svelte',
				`<script lang="ts">import Card from '../entities/Card.svelte'; type Props = { variant?: string; isPrimary?: boolean };</script>`,
			),
		).toEqual([
			expect.stringContaining('closed-variants'),
			expect.stringContaining('no-boolean-variants'),
			expect.stringContaining('one-way-imports'),
		]);
		expect(
			findStructuralProblems(
				'inputs/Otp.svelte',
				`<input type="number" name="otpCode" onpaste={(e) => e.preventDefault()} />`,
			),
		).toEqual([
			expect.stringContaining('no-paste-block'),
			expect.stringContaining('no-number-input-for-codes'),
		]);
	});
});
