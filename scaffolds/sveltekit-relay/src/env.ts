import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
	PUBLIC_NOMI_URL: {
		description: 'Base URL of the project Nomi Relay backend.',
		public: true,
		schema: (v) => v ?? ''
	},
	PUBLIC_NOMI_KEY: {
		description: 'Publishable API key for the project Nomi Relay backend.',
		public: true,
		schema: (v) => v ?? ''
	},
	ADMIN_PIN: { description: 'Optional PIN protecting /admin routes when enabled.', schema: (v) => v },
	NOMI_PREVIEW: {
		description: 'Set by the Nomi preview runtime.',
		schema: (v) => v
	}
});
