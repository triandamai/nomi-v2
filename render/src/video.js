// A video to an MP4 with fframes. The image holds a warm fframes project (FFRAMES_WARM: the template
// `cargo fframes new nomi-video --backend cpu` made, its crates vendored and built once). A job gets a
// copy of it with Sora's own modules (src/*.rs but main.rs) and media in place of the template's, so
// only her crate compiles (seconds) and the command line, Cargo.toml, build.rs and the crates stay
// the service's. Her src/lib.rs exports `NomiVideoMedia` and `NomiVideoVideo::new(&media, &title)`.
import { readFile, rm } from 'node:fs/promises';
import { join } from 'node:path';
import { writeFiles } from './job.js';
import { RenderError, jobEnv, run } from './run.js';

export const BUILD_TIMEOUT = 10 * 60_000;
export const RENDER_TIMEOUT = 10 * 60_000;
const BINARY = 'nomi-video';

const lastLines = (text, count = 40) => text.trim().split('\n').slice(-count).join('\n');

export async function renderVideo(job, dir, warm = process.env.FFRAMES_WARM) {
	if (!warm) throw new RenderError('videos can’t be made here yet');
	const project = join(dir, 'video');
	const env = jobEnv(dir, { CARGO_HOME: process.env.JOB_CARGO_HOME || join(dir, '.cargo-home'), CARGO_TERM_COLOR: 'never' });
	// The warm project, copied as the job user so the job owns its copy (and can't touch the original).
	const copy = await run('cp', ['-R', warm, project], { cwd: dir, env, timeoutMs: 120_000 });
	if (copy.code !== 0) throw new RenderError('the video project couldn’t be prepared', copy.stderr);
	// The template's own video goes; Sora's takes its place. Media is merged over the starter font.
	await rm(join(project, 'src'), { recursive: true, force: true });
	await writeFiles(project, job.files);
	const main = await readFile(join(warm, 'src', 'main.rs'));
	await writeFiles(project, [{ path: 'src/main.rs', bytes: main }]);

	const build = await run('cargo', ['build', '--release', '--offline'], { cwd: project, env, timeoutMs: BUILD_TIMEOUT });
	if (build.timedOut) throw new RenderError('the video took too long to compile', lastLines(build.stderr));
	if (build.code !== 0) throw new RenderError('the video’s code didn’t compile', lastLines(build.stderr, 80));

	const out = join(dir, 'out.mp4');
	const args = ['render', '-o', out];
	if (job.title) args.push('--title', job.title);
	const rendered = await run(join(project, 'target', 'release', BINARY), args, { cwd: project, env, timeoutMs: RENDER_TIMEOUT });
	if (rendered.timedOut) throw new RenderError('the video took too long to render', lastLines(rendered.stderr));
	if (rendered.code !== 0) throw new RenderError('the video didn’t render', lastLines(rendered.stderr + rendered.stdout, 80));
	return { bytes: await readFile(out), contentType: 'video/mp4', extension: 'mp4' };
}
