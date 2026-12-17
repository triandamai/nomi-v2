const SAFE_FLOW_NAME = /^[A-Z]{2,10}-\d{2}-[a-z0-9]+(?:-[a-z0-9]+)*\.flow\.json$/;
const SAFE_DOMAIN = /^[A-Z]{2,10}$/;
const SAFE_SLUG = /^[a-z0-9]+(-[a-z0-9]+)*$/;
const SAFE_REF = /^[A-Za-z0-9._/-]{1,120}$/;

function json(data, status = 200, extraHeaders = {}) {
	return new Response(JSON.stringify(data), {
		status,
		headers: {
			'content-type': 'application/json; charset=utf-8',
			'cache-control': 'no-store',
			...extraHeaders,
		},
	});
}

export function isSameOrigin(request, url) {
	const origin = request.headers.get('origin');
	if (!origin) return true;
	return origin === url.origin;
}

function resolveToken(request, env) {
	const headerToken = request.headers.get('x-github-token')?.trim();
	if (headerToken) return { token: headerToken, source: 'user' };
	const envToken = env.GITHUB_TOKEN?.trim();
	if (envToken) return { token: envToken, source: 'server' };
	return { token: '', source: 'none' };
}

function encodeBase64Utf8(text) {
	const bytes = new TextEncoder().encode(text);
	let binary = '';
	for (let i = 0; i < bytes.length; i++) binary += String.fromCharCode(bytes[i]);
	return btoa(binary);
}

function decodeBase64Utf8(b64) {
	const clean = b64.replace(/\s+/g, '');
	const binary = atob(clean);
	const bytes = new Uint8Array(binary.length);
	for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
	return new TextDecoder().decode(bytes);
}

function parseSemver(branch) {
	const m = branch.match(/^staging\/(\d+)\.(\d+)\.(\d+)$/);
	if (!m) return null;
	return [Number(m[1]), Number(m[2]), Number(m[3])];
}

export function pickNewestStagingBranch(branchNames) {
	const staging = branchNames
		.map((name) => ({ name, v: parseSemver(name) }))
		.filter((item) => item.v !== null)
		.sort((a, b) => b.v[0] - a.v[0] || b.v[1] - a.v[1] || b.v[2] - a.v[2]);
	return staging[0]?.name ?? 'main';
}

function buildStarterFlowJson(id, title, route) {
	const slugBase = id.toLowerCase();
	const liveRoute = route.replace(/\/\([^)]+\)/g, '') || '/';
	const fDesktop = `${slugBase}-desktop`;
	const fMobile = `${slugBase}-mobile`;
	const fError = `${slugBase}-error`;

	return JSON.stringify(
		{
			version: 1,
			storyId: id,
			route,
			sections: [
				{ id: `${slugBase}-main`, title: `${id} — ${title}`, frameIds: [fDesktop, fMobile, fError] },
			],
			frames: [
				{
					id: fDesktop,
					name: `${id} / Desktop · Populated`,
					x: 0,
					y: 0,
					width: 1280,
					height: 800,
					state: 'populated',
					viewport: 'desktop',
					platform: 'web',
					liveRoute,
					caption: `Open ${liveRoute} and complete the primary builder action.`,
				},
				{
					id: fMobile,
					name: `${id} / Mobile · 390px`,
					x: 1420,
					y: 0,
					width: 390,
					height: 844,
					state: 'mobile',
					viewport: 'mobile',
					platform: 'web',
					liveRoute,
					caption: `Mobile reflow for ${liveRoute} at 390px.`,
				},
				{
					id: fError,
					name: `${id} / Error state`,
					x: 1420,
					y: 940,
					width: 390,
					height: 844,
					state: 'error',
					viewport: 'mobile',
					platform: 'web',
					liveRoute,
					caption: 'Plain-language error state with retry and preserved input.',
				},
			],
			edges: [
				{ id: `${slugBase}-e1`, fromFrameId: fDesktop, toFrameId: fMobile, fromSide: 'right', toSide: 'left', label: 'Mobile viewport', kind: 'branch' },
				{ id: `${slugBase}-e2`, fromFrameId: fDesktop, toFrameId: fError, fromSide: 'bottom', toSide: 'top', label: 'Request fails', kind: 'error' },
			],
		},
		null,
		2,
	);
}

function linkFlowInMarkdown(markdown, flowRel) {
	if (/^- \*\*Flow:\*\*/m.test(markdown)) {
		return markdown.replace(/^- \*\*Flow:\*\*.+$/m, `- **Flow:** \`${flowRel}\``);
	}
	return markdown.replace(/^- \*\*Preview:\*\*.*$/m, (line) => `${line}\n- **Flow:** \`${flowRel}\``);
}

function addStoryRowToIndex(indexMarkdown, domain, id, mdFile, title, route) {
	const row = `| [${id}](flows/${mdFile}) | ${title} | \`${route}\` | \`proposed\` |`;
	const lines = indexMarkdown.split('\n');
	const heading = lines.findIndex((l) => l === `## ${domain}` || l.startsWith(`## ${domain} `));
	if (heading === -1) {
		const body = lines.join('\n').replace(/\n+$/, '');
		return `${body}\n\n## ${domain}\n\n| ID | Story | Routes | Status |\n|---|---|---|---|\n${row}\n`;
	}
	let last = heading;
	for (let i = heading + 1; i < lines.length && !lines[i].startsWith('## '); i++) {
		if (lines[i].startsWith('|')) last = i;
	}
	lines.splice(last + 1, 0, row);
	return lines.join('\n');
}

export function createGalleryHandler({ fetcher = globalThis.fetch } = {}) {
	async function gh(repo, path, token, init = {}) {
		const headers = new Headers(init.headers);
		headers.set('accept', headers.get('accept') || 'application/vnd.github+json');
		headers.set('user-agent', 'nomi-flows-worker');
		headers.set('x-github-api-version', '2022-11-28');
		if (token) headers.set('authorization', `Bearer ${token}`);
		return fetcher(`https://api.github.com/repos/${repo}${path}`, { ...init, headers });
	}

	async function resolveBaseBranch(repo, token, requested) {
		if (requested && SAFE_REF.test(requested)) return requested;
		const res = await gh(repo, '/branches?per_page=100', token);
		if (!res.ok) return 'main';
		const list = await res.json();
		if (!Array.isArray(list)) return 'main';
		return pickNewestStagingBranch(list.map((b) => b.name).filter(Boolean));
	}

	async function getContentFile(repo, filePath, ref, token) {
		const res = await gh(repo, `/contents/${filePath}?ref=${encodeURIComponent(ref)}`, token);
		if (!res.ok) return null;
		const data = await res.json();
		if (!data || typeof data.content !== 'string') return null;
		return { sha: data.sha, text: decodeBase64Utf8(data.content) };
	}

	async function putContentFile(repo, filePath, branch, content, message, token, sha) {
		const body = {
			message,
			content: encodeBase64Utf8(content),
			branch,
			...(sha ? { sha } : {}),
		};
		const res = await gh(repo, `/contents/${filePath}`, token, {
			method: 'PUT',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify(body),
		});
		if (!res.ok) {
			const detail = await res.text().catch(() => '');
			throw new Error(`GitHub write failed for ${filePath} (${res.status}): ${detail.slice(0, 140)}`);
		}
		return res.json();
	}

	async function createBranchFrom(repo, baseBranch, newBranch, token) {
		const refRes = await gh(repo, `/git/ref/heads/${encodeURIComponent(baseBranch)}`, token);
		if (!refRes.ok) throw new Error(`Could not resolve base branch ${baseBranch}`);
		const refData = await refRes.json();
		const baseSha = refData?.object?.sha;
		if (!baseSha) throw new Error(`Missing commit SHA for ${baseBranch}`);
		const createRes = await gh(repo, '/git/refs', token, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ ref: `refs/heads/${newBranch}`, sha: baseSha }),
		});
		if (!createRes.ok) throw new Error(`Could not create branch ${newBranch}`);
		return baseSha;
	}

	async function openPullRequest(repo, { title, head, base, body }, token) {
		const res = await gh(repo, '/pulls', token, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ title, head, base, body }),
		});
		if (!res.ok) return null;
		return res.json();
	}

	return {
		async fetch(request, env) {
			const url = new URL(request.url);
			const repo = env.GITHUB_REPO || 'triandamai/nomi-v2';
			const flowsEnv = env.FLOWS_ENV || 'staging';
			const appOrigin = env.PUBLIC_APP_ORIGIN || (flowsEnv === 'production' ? 'https://app.nomi.build' : 'https://app-staging.nomi.build');
			const landingOrigin = env.PUBLIC_LANDING_ORIGIN || (flowsEnv === 'production' ? 'https://nomi.build' : 'https://staging.nomi.build');

			if (url.pathname === '/' || url.pathname === '') {
				return Response.redirect(new URL('/flows', url), 302);
			}

			if (url.pathname === '/api/flows/config' && request.method === 'GET') {
				const { token, source } = resolveToken(request, env);
				return json({
					ok: true,
					env: flowsEnv,
					repo,
					appOrigin,
					landingOrigin,
					serverGitHubConfigured: Boolean(env.GITHUB_TOKEN?.trim()),
					canWrite: Boolean(token),
					tokenSource: source,
				});
			}

			if (url.pathname === '/api/flows/deploys' && request.method === 'GET') {
				const { token } = resolveToken(request, env);
				const baseBranch = await resolveBaseBranch(repo, token, url.searchParams.get('branch') || '');
				const commitsRes = await gh(repo, `/commits?sha=${encodeURIComponent(baseBranch)}&per_page=15`, token);
				if (!commitsRes.ok) {
					return json({ ok: false, message: 'Could not read deploy history from GitHub.' }, 502);
				}
				const commits = await commitsRes.json();
				const stagingUrl = env.STAGING_FLOWS_URL || 'https://nomi-gallery-staging.nomi.workers.dev/flows';
				const prodUrl = env.PROD_FLOWS_URL || 'https://nomi-gallery.nomi.workers.dev/flows';
				const deploys = (Array.isArray(commits) ? commits : []).map((c, index) => {
					const subject = String(c.commit?.message || '').split('\n')[0] || 'Commit';
					const prMatch = subject.match(/#(\d+)/);
					const sha = String(c.sha || '').slice(0, 7);
					const envName = flowsEnv === 'production' && index === 0 ? 'production' : baseBranch.startsWith('staging/') ? 'staging' : 'branch';
					return {
						id: `gh-${sha}`,
						env: envName,
						branch: baseBranch,
						sha,
						title: subject,
						author: c.author?.login || c.commit?.author?.name || 'team',
						deployedAt: c.commit?.committer?.date || new Date().toISOString(),
						prNumber: prMatch ? Number(prMatch[1]) : undefined,
						commitUrl: c.html_url,
						runUrl: `https://github.com/${repo}/actions`,
						url: envName === 'production' ? prodUrl : stagingUrl,
						deployedBy: 'github-actions[bot]',
						current: index === 0,
					};
				});
				return json({ ok: true, baseBranch, deploys });
			}

			if (url.pathname === '/api/flows/doc' && request.method === 'GET') {
				const file = url.searchParams.get('file')?.trim() || '';
				const ref = url.searchParams.get('ref')?.trim() || '';
				if (!SAFE_FLOW_NAME.test(file)) {
					return json({ ok: false, message: 'Invalid .flow.json filename.' }, 400);
				}
				if (ref && !SAFE_REF.test(ref)) {
					return json({ ok: false, message: 'Invalid git reference.' }, 400);
				}
				const { token } = resolveToken(request, env);
				const targetRef = ref || (await resolveBaseBranch(repo, token, ''));
				const res = await gh(repo, `/contents/docs/ux/flows/${file}?ref=${encodeURIComponent(targetRef)}`, token, {
					headers: { accept: 'application/vnd.github.raw+json' },
				});
				if (!res.ok) {
					return json({ ok: false, message: 'Flow file not found on that branch.' }, res.status === 404 ? 404 : 502);
				}
				const text = await res.text();
				return json({ ok: true, file, ref: targetRef, json: text });
			}

			if (url.pathname === '/api/flows/save' && request.method === 'POST') {
				if (!isSameOrigin(request, url)) {
					return json({ ok: false, message: 'Cross-origin requests are not allowed.' }, 403);
				}
				const { token } = resolveToken(request, env);
				if (!token) {
					return json({ ok: false, message: 'Connect GitHub to save flow edits directly to the repository.' }, 401);
				}
				let payload;
				try {
					payload = await request.json();
				} catch {
					return json({ ok: false, message: 'Invalid request body.' }, 400);
				}
				const file = String(payload?.file || '').trim();
				if (!SAFE_FLOW_NAME.test(file)) {
					return json({ ok: false, message: 'Invalid .flow.json filename.' }, 400);
				}
				let parsed;
				try {
					parsed = JSON.parse(String(payload?.json || ''));
				} catch {
					return json({ ok: false, message: 'Invalid .flow.json payload.' }, 400);
				}
				if (!parsed || typeof parsed !== 'object' || parsed.version !== 1 || !Array.isArray(parsed.frames)) {
					return json({ ok: false, message: 'Invalid .flow.json document structure.' }, 400);
				}

				const storyId = file.split('-').slice(0, 2).join('-');
				const formatted = `${JSON.stringify(parsed, null, 2)}\n`;
				const flowRel = `docs/ux/flows/${file}`;
				const mdRel = `docs/ux/flows/${file.replace(/\.flow\.json$/, '.md')}`;

				try {
					const baseBranch = await resolveBaseBranch(repo, token, String(payload?.baseBranch || ''));
					const stamp = Date.now().toString(36);
					const branch = `flows/${storyId.toLowerCase()}-${stamp}`;
					await createBranchFrom(repo, baseBranch, branch, token);

					const existingFlow = await getContentFile(repo, flowRel, branch, token);
					const commitMsg = String(payload?.message || '').trim() || `feat(flows): update ${storyId} flow map`;
					const flowCommit = await putContentFile(repo, flowRel, branch, formatted, commitMsg, token, existingFlow?.sha);

					const existingMd = await getContentFile(repo, mdRel, branch, token);
					if (existingMd) {
						const linked = linkFlowInMarkdown(existingMd.text, flowRel);
						if (linked !== existingMd.text) {
							await putContentFile(repo, mdRel, branch, linked, `docs(ux): link ${storyId} flow file`, token, existingMd.sha);
						}
					}

					const pr = await openPullRequest(
						repo,
						{
							title: commitMsg,
							head: branch,
							base: baseBranch,
							body: `Updated \`${flowRel}\` from Nomi Flows (${flowsEnv}).`,
						},
						token,
					);

					return json({
						ok: true,
						path: flowRel,
						branch,
						baseBranch,
						commitUrl: flowCommit?.commit?.html_url ?? null,
						prUrl: pr?.html_url ?? null,
						prNumber: pr?.number ?? null,
					});
				} catch {
					return json({ ok: false, message: 'Could not save to GitHub. Check repository permissions and try again.' }, 502);
				}
			}

			if (url.pathname === '/api/flows/create-story' && request.method === 'POST') {
				if (!isSameOrigin(request, url)) {
					return json({ ok: false, message: 'Cross-origin requests are not allowed.' }, 403);
				}
				const { token } = resolveToken(request, env);
				if (!token) {
					return json({ ok: false, message: 'Connect GitHub to create user stories from staging or production.' }, 401);
				}
				let payload;
				try {
					payload = await request.json();
				} catch {
					return json({ ok: false, message: 'Invalid request body.' }, 400);
				}
				const domain = String(payload?.domain || '').trim().toUpperCase();
				const slug = String(payload?.slug || '').trim().toLowerCase();
				const title = String(payload?.title || '').trim();
				const route = String(payload?.route || '/').trim();
				if (!SAFE_DOMAIN.test(domain) || !SAFE_SLUG.test(slug) || !title || !route.startsWith('/')) {
					return json({ ok: false, message: 'Provide a valid domain, kebab-case slug, title, and route starting with /.' }, 400);
				}

				try {
					const baseBranch = await resolveBaseBranch(repo, token, String(payload?.baseBranch || ''));
					const dirRes = await gh(repo, `/contents/docs/ux/flows?ref=${encodeURIComponent(baseBranch)}`, token);
					if (!dirRes.ok) throw new Error('Could not list stories');
					const entries = await dirRes.json();
					const usedNums = (Array.isArray(entries) ? entries : [])
						.map((e) => String(e.name || '').match(new RegExp(`^${domain}-(\\d{2})-.*\\.md$`)))
						.filter(Boolean)
						.map((m) => Number(m[1]));
					const nextNum = String((usedNums.length ? Math.max(...usedNums) : 0) + 1).padStart(2, '0');
					const id = `${domain}-${nextNum}`;
					const mdFile = `${id}-${slug}.md`;
					const flowFile = `${id}-${slug}.flow.json`;
					const flowRel = `docs/ux/flows/${flowFile}`;

					const templateFile = await getContentFile(repo, 'docs/ux/flows/_TEMPLATE.md', baseBranch, token);
					const indexFile = await getContentFile(repo, 'docs/ux/INDEX.md', baseBranch, token);
					if (!templateFile || !indexFile) throw new Error('Missing story template or index');

					const storyMd = templateFile.text
						.replace(/^# .+$/m, `# ${id} — ${title}`)
						.replace(/^- \*\*Status:\*\* .+$/m, '- **Status:** `proposed`')
						.replace(/^- \*\*Domain:\*\* .+$/m, `- **Domain:** ${domain}`)
						.replace(/^- \*\*Routes:\*\* .+$/m, `- **Routes:** \`${route}\``)
						.replace(/^- \*\*Flow:\*\* .+$/m, `- **Flow:** \`${flowRel}\``);
					const flowJson = `${buildStarterFlowJson(id, title, route)}\n`;
					const nextIndex = addStoryRowToIndex(indexFile.text, domain, id, mdFile, title, route);

					const branch = `flows/${id.toLowerCase()}-${slug}`;
					await createBranchFrom(repo, baseBranch, branch, token);
					await putContentFile(repo, `docs/ux/flows/${mdFile}`, branch, storyMd, `feat(ux): add ${id} user story`, token);
					await putContentFile(repo, flowRel, branch, flowJson, `feat(flows): add ${id} starter flow manifest`, token);
					await putContentFile(repo, 'docs/ux/INDEX.md', branch, nextIndex, `docs(ux): index ${id}`, token, indexFile.sha);

					const pr = await openPullRequest(
						repo,
						{
							title: `feat(flows): add ${id} — ${title}`,
							head: branch,
							base: baseBranch,
							body: `Created \`docs/ux/flows/${mdFile}\` and \`${flowRel}\` from Nomi Flows (${flowsEnv}).`,
						},
						token,
					);

					return json({
						ok: true,
						story: {
							id,
							slug,
							file: mdFile,
							domain,
							title,
							status: 'proposed',
							routes: [route],
							routeFiles: [],
							previewUrl: null,
							pr: pr?.number ? `#${pr.number}` : null,
							flowPath: flowRel,
							flowJson,
							capturedFrameCount: 0,
							userStory: '',
							acceptance: [],
							happyPath: [],
							states: [],
							components: [],
						},
						branch,
						baseBranch,
						prUrl: pr?.html_url ?? null,
						prNumber: pr?.number ?? null,
					});
				} catch {
					return json({ ok: false, message: 'Could not create the user story PR on GitHub.' }, 502);
				}
			}

			return env.ASSETS.fetch(request);
		},
	};
}

export default createGalleryHandler();
