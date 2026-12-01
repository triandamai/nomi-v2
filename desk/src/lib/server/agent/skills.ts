// The instagram-agent-skill pack (MIT, ./skill/LICENSE.md), loaded on demand like Claude skills:
// the system prompt lists names and one-line descriptions, `load_skill` returns the full text.
import plan from './skill/ig-plan.md?raw';
import reel from './skill/ig-reel.md?raw';
import caption from './skill/ig-caption.md?raw';
import carousel from './skill/ig-carousel.md?raw';
import story from './skill/ig-story.md?raw';
import repurpose from './skill/ig-repurpose.md?raw';
import human from './skill/ig-human.md?raw';
import dm from './skill/ig-dm.md?raw';
import comment from './skill/ig-comment.md?raw';
import audit from './skill/ig-audit.md?raw';
import hooks from './skill/hooks.json';

const RAW: Record<string, string> = {
	'ig-plan': plan,
	'ig-reel': reel,
	'ig-caption': caption,
	'ig-carousel': carousel,
	'ig-story': story,
	'ig-repurpose': repurpose,
	'ig-human': human,
	'ig-dm': dm,
	'ig-comment': comment,
	'ig-audit': audit,
};

function frontmatter(md: string) {
	const m = /^---\n([\s\S]*?)\n---\n/.exec(md);
	const fm = m?.[1] ?? '';
	const desc = /description:\s*>-?\s*\n([\s\S]*?)(?:\n\S|$)/.exec(fm)?.[1] ?? /description:\s*(.+)/.exec(fm)?.[1] ?? '';
	return { body: m ? md.slice(m[0].length) : md, description: desc.replace(/\s+/g, ' ').trim() };
}

export const SKILLS = Object.fromEntries(Object.entries(RAW).map(([name, md]) => [name, frontmatter(md)]));
export const SKILL_NAMES = Object.keys(SKILLS) as [string, ...string[]];

/** How the skill's local files and scripts map onto Nomi Desk. Prepended to every loaded skill. */
const ADAPTER = `NOMI DESK ADAPTER (read first; it overrides the paths and commands below):
- ~/.claude/instagram/voice.md = the team voice in get_overview (voice field).
- ~/.claude/instagram/plan.md = the desk calendar: read with list_posts, write with create_post / update_post.
- ~/.claude/instagram/log.md = posted content in the desk (list_posts with status posted) and get_stats.
- ~/.claude/instagram/swipe.md does not exist yet: use the hook formulas from get_hook_formulas.
- python3 humanize.py / detect.py = the humanize_text tool. python3 caption.py = the check_caption tool.
- hookscore.py and beats.py are not ported: judge hooks against the formulas yourself and say the score is your judgement, and estimate spoken length at about 165 words a minute.
- Nothing is posted to Instagram or anywhere else. You write into the desk; people shoot and post.`;

export function loadSkill(name: string): string {
	const s = SKILLS[name];
	if (!s) return `No skill named ${name}. Available: ${SKILL_NAMES.join(', ')}`;
	return `${ADAPTER}\n\n# ${name}\n\n${s.body}`;
}

type Hook = Record<string, unknown>;
export function hookFormulas(): string {
	const h = hooks as { rules?: unknown; hooks?: Hook[] };
	// The regexes are for the scorer script, not for writing; leave them out.
	return JSON.stringify({ rules: h.rules, formulas: (h.hooks ?? []).map(({ match: _match, ...rest }) => rest) });
}
