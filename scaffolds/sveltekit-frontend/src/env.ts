import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
	NOMI_PREVIEW: {
		description: 'Set by the Nomi preview runtime.',
		schema: (v) => v
	}
});
