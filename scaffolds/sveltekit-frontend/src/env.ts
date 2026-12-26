import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
	DATABASE_URL: { description: 'Database connection string.', schema: (v) => v },
	ADMIN_PIN: { description: 'Optional PIN protecting /admin routes when enabled.', schema: (v) => v },
	NOMI_PREVIEW: {
		description: 'Set by the Nomi preview runtime.',
		schema: (v) => v
	}
});
