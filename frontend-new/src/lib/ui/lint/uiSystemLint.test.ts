import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const uiDir = fileURLToPath(new URL('..', import.meta.url));
const indexPath = join(uiDir, 'INDEX.md');

const LAYER_ORDER: Record<string, number> = {
	primitives: 1,
	blocks: 2,
	shells: 3,
};

function collectSvelte(dir: string, root = dir): string[] {
	const out: string[] = [];
	for (const entry of readdirSync(dir)) {
		if (entry === 'lint') continue;
		const full = join(dir, entry);
		if (statSync(full).isDirectory()) {
			out.push(...collectSvelte(full, root));
		} else if (entry.endsWith('.svelte')) {
			out.push(relative(root, full).replace(/\\/g, '/'));
		}
	}
	return out.sort();
}

describe('nomi v4 ui design system lint', () => {
	it('keeps src/lib/ui/INDEX.md in two-way sync with every primitive, block, and shell', () => {
		const files = collectSvelte(uiDir);
		const indexText = readFileSync(indexPath, 'utf8');
		const indexed = [...indexText.matchAll(/`src\/lib\/ui\/([^`]+\.svelte)`/g)].map((m) => m[1]).sort();
		expect(indexed).toEqual(files);
	});

	it('enforces one-way imports, closed primitive contracts, accessibility, and zero comments across src/lib/ui/', () => {
		const files = collectSvelte(uiDir);
		const problems: string[] = [];

		for (const file of files) {
			const source = readFileSync(join(uiDir, file), 'utf8');
			const layer = file.split('/')[0];
			const myRank = LAYER_ORDER[layer] ?? 99;

			if (/<!--|\/\*/.test(source) || /(^|\s)\/\//.test(source)) {
				problems.push(`${file}: no-comments — remove code comments`);
			}

			for (const match of source.matchAll(/from\s+['"]\.\.\/(primitives|blocks|shells)\//g)) {
				const targetRank = LAYER_ORDER[match[1]] ?? 0;
				if (targetRank > myRank) {
					problems.push(`${file}: one-way-imports — ${layer} cannot import from ${match[1]}`);
				}
			}

			if (/from\s+['"](\$app\/|\$lib\/server\/)/.test(source) || /\bfetch\s*\(/.test(source)) {
				problems.push(`${file}: presentational-only — $lib/ui/ cannot import $app/*, $lib/server/*, or call fetch()`);
			}

			if (layer === 'primitives') {
				if (/\bvariant\??:\s*string\b|\bsize\??:\s*string\b|\btone\??:\s*string\b/.test(source)) {
					problems.push(`${file}: closed-variants — use a finite string literal union`);
				}
				if (/\bis(Primary|Secondary|Danger|Ghost|Large|Small)\??:\s*boolean/.test(source)) {
					problems.push(`${file}: no-boolean-variants — use a closed variant/size union prop`);
				}
			}

			if (/type=["']number["'][^>]*(otp|code|pin)/i.test(source)) {
				problems.push(`${file}: no-number-input-for-codes — use type="text" with inputmode="numeric"`);
			}

			if (/onpaste=.*preventDefault/.test(source)) {
				problems.push(`${file}: no-paste-block — never block paste in inputs`);
			}

			if (/transition:\s*all\b|transition-all/.test(source)) {
				problems.push(`${file}: no-transition-all — list explicit transitioned properties`);
			}

			const styleMatch = source.match(/<style[^>]*>([\s\S]*?)<\/style>/);
			if (styleMatch && /#[0-9a-fA-F]{3,8}\b/.test(styleMatch[1])) {
				problems.push(`${file}: no-raw-hex — consume --nv-* OKLCH semantic tokens from tokens.css`);
			}
			if (styleMatch && /(?:font-weight:\s*(?:600|700|800|900|bold)\b|font:\s*(?:600|700|800|900|bold)\s+)/.test(styleMatch[1])) {
				problems.push(`${file}: no-bold-font-weight — use --nv-weight-regular (400) or --nv-weight-medium (500) only`);
			}
			if (styleMatch && /text-transform:\s*uppercase\b/.test(styleMatch[1])) {
				problems.push(`${file}: no-uppercase-eyebrow — remove uppercase eyebrow styling`);
			}
			if (styleMatch && /\b(Fraunces|Georgia|ui-serif)\b/.test(styleMatch[1])) {
				problems.push(`${file}: no-serif-in-product — use --nv-font-sans in product UI`);
			}

			if (/\b[45]\d{2}\s*·\s*[a-z_]+/.test(source)) {
				problems.push(`${file}: no-exposed-error-codes — show plain human copy + next action, never raw HTTP/backend error codes`);
			}
		}

		const authDir = join(uiDir, '../../routes/(auth)');
		for (const file of collectSvelte(authDir)) {
			const source = readFileSync(join(authDir, file), 'utf8');
			if (/\b[45]\d{2}\s*·\s*[a-z_]+|google\s*·\s*\$\{|\balertCode\b/.test(source)) {
				problems.push(`routes/(auth)/${file}: no-exposed-error-codes — never render raw HTTP status or backend error codes in user-facing alerts`);
			}
		}

		const guardedFiles = [
			'../../routes/(app)/+page.svelte',
			'../../routes/(app)/HomeShell.svelte',
			'../../routes/(app)/HomeMain.svelte',
			'../../routes/(app)/chats/+page.svelte',
			'../../routes/(app)/projects/[id]/WorkspacePage.svelte',
			'../../routes/(app)/projects/[id]/DatabaseStudio.svelte',
			'../../routes/(app)/projects/[id]/PresentationStudio.svelte',
			'../../routes/(app)/projects/[id]/VideoStudio.svelte',
			'../../routes/(app)/projects/[id]/panels/BrandingPanel.svelte',
			'../../routes/(app)/projects/[id]/panels/SeoAuditPanel.svelte',
			'../../routes/(app)/projects/[id]/panels/FilesMediaPanel.svelte',
			'../../routes/(app)/projects/[id]/panels/EmailPanel.svelte',
			'../../routes/(app)/projects/[id]/panels/ShowcasePanel.svelte',
			'../../routes/(app)/projects/[id]/panels/AnalyticsPanel.svelte',
			'../../routes/(app)/projects/[id]/panels/RoadmapPanel.svelte',
			'../../routes/(app)/projects/[id]/panels/PersonalizePanel.svelte',
			'../../routes/(app)/projects/[id]/panels/MemoryPanel.svelte',
			'../../routes/(app)/projects/[id]/panels/SkillsPanel.svelte',
			'../../routes/(app)/projects/[id]/panels/AppMoreSettingsPanel.svelte',
			'../../routes/(app)/projects/[id]/panels/DeploymentsPanel.svelte',
			'../../routes/(app)/projects/[id]/panels/DomainSeoPanel.svelte',
			'../../routes/(app)/projects/[id]/panels/IssuesPanel.svelte',
			'../../routes/(app)/projects/[id]/panels/MonitorUsagePanel.svelte',
			'../../routes/(app)/projects/[id]/panels/PublishShareExportDialogs.svelte',
			'../../routes/(app)/projects/[id]/panels/SecretsPanel.svelte',
			'../../routes/(app)/projects/[id]/panels/TeamSettingsPanel.svelte',
			'../../routes/(app)/projects/[id]/components/SplitPane.svelte',
			'../../routes/(app)/projects/[id]/components/PreviewStage.svelte',
			'../../routes/(app)/projects/[id]/components/CodeBrowser.svelte',
			'../../routes/(app)/projects/[id]/components/TurnQueueTray.svelte',
			'../../routes/(app)/chat/[id]/design/+page.svelte',
			'../design/DesignStudio.svelte',
		];
		for (const rel of guardedFiles) {
			const source = readFileSync(join(uiDir, rel), 'utf8');
			if (/\b[45]\d{2}\s*·\s*[a-z_]+|\balertCode\b|\bstatus:\s*data\.status\b/.test(source)) {
				problems.push(`${rel}: no-exposed-error-codes — never render raw HTTP status or backend error codes in user-facing UI`);
			}
		}

		expect(problems).toEqual([]);
	});
});
