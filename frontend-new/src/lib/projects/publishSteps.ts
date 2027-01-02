import { m } from '$lib/paraglide/messages';

export type PublishStep = { title: string; status: 'done' | 'current' | 'upcoming' };

/** Where an app keeps its data: on the shared Relay, in a database of its own, or nowhere. */
export type PublishData = 'relay' | 'own' | 'none';

type Stage = 'ready' | 'secrets' | 'build' | 'image' | 'database' | 'start' | 'check';

const STAGE_OF: Record<string, Stage> = {
	preparing: 'ready',
	cloud_run_identity: 'secrets',
	cloud_run_secrets: 'secrets',
	build: 'build',
	image: 'image',
	migrations: 'database',
	cloud_run_deploy: 'start',
	cloud_run_check: 'check',
};

/** A running publish as a list in plain words; null when its host never says where it is. */
export function publishSteps(step: string | null | undefined, data: PublishData): PublishStep[] | null {
	const stage = step ? STAGE_OF[step] : undefined;
	if (!stage) return null;
	const titles: Record<Stage, string> = {
		ready: data === 'relay' ? m.publish_step_database() : m.publish_step_ready(),
		database: m.publish_step_database(),
		secrets: m.publish_step_secrets(),
		build: m.publish_step_build(),
		image: m.publish_step_image(),
		start: m.publish_step_start(),
		check: m.publish_step_check(),
	};
	const ownDatabase = data === 'own' || stage === 'database';
	const stages: Stage[] = ['ready', 'secrets', 'build', 'image', ...(ownDatabase ? (['database'] as const) : []), 'start', 'check'];
	const at = stages.indexOf(stage);
	return stages.map((one, index) => ({ title: titles[one], status: index < at ? 'done' : index === at ? 'current' : 'upcoming' }));
}

const FAILED: Record<string, () => string> = {
	preparing: m.publish_failed_database,
	migrations: m.publish_failed_database,
	cloud_run_identity: m.publish_failed_secrets,
	cloud_run_secrets: m.publish_failed_secrets,
	fly_secrets: m.publish_failed_secrets,
	build: m.publish_failed_build,
	build_image: m.publish_failed_build,
	build_runner: m.publish_failed_build,
	image: m.publish_failed_image,
	artifact_upload: m.publish_failed_image,
	cloud_run_deploy: m.publish_failed_start,
	fly_machine_deploy: m.publish_failed_start,
	cloud_run_check: m.publish_failed_check,
};

/** The step a publish failed at, as it reads in "Publishing stopped at the … step". */
export const failedStep = (step: string): string => (FAILED[step] ?? m.publish_failed_publish)();
