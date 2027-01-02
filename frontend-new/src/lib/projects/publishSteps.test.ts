import { describe, expect, it } from 'vitest';
import { m } from '$lib/paraglide/messages';
import { failedStep, publishSteps, type PublishData } from './publishSteps';

const shown = (step: string | null, data: PublishData = 'relay') => publishSteps(step, data)?.map((one) => [one.title, one.status]);

describe('the steps of a publish', () => {
	it('says in plain words what is done, what it is at and what comes next', () => {
		expect(shown('build')).toEqual([
			[m.publish_step_database(), 'done'],
			[m.publish_step_secrets(), 'done'],
			[m.publish_step_build(), 'current'],
			[m.publish_step_image(), 'upcoming'],
			[m.publish_step_start(), 'upcoming'],
			[m.publish_step_check(), 'upcoming'],
		]);
	});

	it('starts with the database, and with getting ready for an app that keeps no data', () => {
		expect(shown('preparing')?.[0]).toEqual(['Preparing database', 'current']);
		expect(shown('preparing', 'none')?.[0]).toEqual([m.publish_step_ready(), 'current']);
	});

	it('prepares an app’s own database right before its new version starts', () => {
		expect(shown('migrations', 'own')?.slice(3, 6)).toEqual([
			[m.publish_step_image(), 'done'],
			['Preparing database', 'current'],
			[m.publish_step_start(), 'upcoming'],
		]);
		expect(shown('preparing', 'own')?.filter(([title]) => title === 'Preparing database')).toHaveLength(1);
	});

	it('keeps each of Google’s steps inside one of ours', () => {
		const at = (step: string) => shown(step)?.find(([, status]) => status === 'current')?.[0];
		expect(['cloud_run_identity', 'cloud_run_secrets', 'image', 'migrations', 'cloud_run_deploy', 'cloud_run_check'].map(at)).toEqual([
			m.publish_step_secrets(),
			m.publish_step_secrets(),
			m.publish_step_image(),
			m.publish_step_database(),
			m.publish_step_start(),
			m.publish_step_check(),
		]);
	});

	it('has no steps to show when the host never says where it is', () => {
		expect(publishSteps(null, 'relay')).toBeNull();
		expect(publishSteps('something_else', 'relay')).toBeNull();
	});
});

describe('the step a publish failed at', () => {
	it('reads as words, never as the name the server uses', () => {
		expect(failedStep('build')).toBe('build');
		expect(failedStep('cloud_run_deploy')).toBe(m.publish_failed_start());
		for (const step of ['preparing', 'cloud_run_identity', 'migrations', 'fly_machine_deploy', 'cloudflare_upload', 'never_heard_of', 'interrupted']) {
			expect(failedStep(step)).not.toContain('_');
			expect(failedStep(step)).not.toBe(step);
		}
	});
});
