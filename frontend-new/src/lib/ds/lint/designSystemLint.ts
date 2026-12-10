import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join, normalize, relative } from 'node:path';

const LAYER_ORDER: Record<string, number> = {
	tokens: 0,
	foundations: 1,
	typography: 1,
	primitives: 2,
	components: 3,
	entities: 4,
	shells: 5,
};

const BANNED_PRIMITIVE_NAMES = /\b(pricing|billing|project|settings|primary|secondary|compact|large|small|pro)\b/i;
const BOOLEAN_VARIANT_PROP = /\b(isPrimary|isSecondary|isDanger|isGhost|isSmall|isLarge)\s*\??:/g;
const OPEN_VARIANT_PROP = /\b(variant|size)\s*\??:\s*(string|number)\b/g;
const RELATIVE_IMPORT = /\bfrom\s+['"](\.[^'"]+)['"]/g;
const PASTE_BLOCK = /\bonpaste\s*=\s*\{[^}]*preventDefault\s*\(\s*\)\s*;?\s*\}/gi;
const NUMBER_CODE_INPUT = /<input\b[^>]*\btype\s*=\s*["']number["'][^>]*\b(?:name|id|autocomplete)\s*=\s*["'][^"']*(?:otp|code|pin|phone|tel|postcode|zip)[^"']*["']/gi;

export function findStructuralProblems(file: string, source: string): string[] {
	const problems: string[] = [];
	const normalized = file.replace(/\\/g, '/');
	const parts = normalized.split('/');
	const layer = parts[0];
	const base = parts[parts.length - 1]?.replace(/\.svelte$/, '') ?? '';

	if (layer === 'primitives') {
		const words = base.replace(/([a-z])([A-Z])/g, '$1 $2').replace(/[-_]/g, ' ');
		if (BANNED_PRIMITIVE_NAMES.test(words)) {
			problems.push(`primitive-naming: rename ${base} for what it is and move variant/context into props`);
		}
		for (const match of source.matchAll(OPEN_VARIANT_PROP)) {
			problems.push(`closed-variants: ${match[1]} must be a closed union type, not ${match[2]}`);
		}
		for (const match of source.matchAll(BOOLEAN_VARIANT_PROP)) {
			problems.push(`no-boolean-variants: replace ${match[1]} with a typed variant or size union prop`);
		}
	}

	if (layer in LAYER_ORDER) {
		const sourceRank = LAYER_ORDER[layer];
		for (const match of source.matchAll(RELATIVE_IMPORT)) {
			const resolved = normalize(join(dirname(normalized), match[1])).replace(/\\/g, '/');
			const targetLayer = resolved.split('/')[0];
			if (targetLayer in LAYER_ORDER && LAYER_ORDER[targetLayer] > sourceRank) {
				problems.push(`one-way-imports: ${layer} cannot import from higher layer ${targetLayer} (${match[1]})`);
			}
		}
	}

	for (const _ of source.matchAll(PASTE_BLOCK)) {
		problems.push('no-paste-block: do not block paste in form inputs');
	}
	for (const _ of source.matchAll(NUMBER_CODE_INPUT)) {
		problems.push('no-number-input-for-codes: use type="text" with inputmode="numeric" instead of type="number"');
	}

	return problems;
}

export function findIndexSyncProblems(dsDir: string, indexPath: string): string[] {
	const problems: string[] = [];
	const indexText = readFileSync(indexPath, 'utf8');
	const indexedPaths = [...indexText.matchAll(/`(src\/lib\/ds\/[^`]+\.svelte)`/g)].map((m) => m[1]);

	for (const path of indexedPaths) {
		const abs = join(dsDir, path.replace(/^src\/lib\/ds\//, ''));
		if (!existsSync(abs)) {
			problems.push(`index-in-sync: INDEX.md lists missing file ${path}`);
		}
	}

	const indexedSet = new Set(indexedPaths);
	for (const folder of ['typography', 'primitives']) {
		const dir = join(dsDir, folder);
		if (!existsSync(dir)) continue;
		for (const entry of readdirSync(dir, { withFileTypes: true })) {
			if (!entry.isFile() || !entry.name.endsWith('.svelte')) continue;
			const expected = `src/lib/ds/${folder}/${entry.name}`;
			if (!indexedSet.has(expected)) {
				problems.push(`index-in-sync: ${expected} is missing from INDEX.md`);
			}
		}
	}

	return problems;
}

export function collectSvelteFiles(dir: string, root = dir): string[] {
	return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
		const full = join(dir, entry.name);
		if (entry.isDirectory()) return collectSvelteFiles(full, root);
		return entry.name.endsWith('.svelte') ? [relative(root, full).replace(/\\/g, '/')] : [];
	});
}
