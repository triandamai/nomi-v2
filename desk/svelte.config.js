import adapter from '@sveltejs/adapter-node';

/** @type {import('@sveltejs/kit').Config} */
export default {
	compilerOptions: { runes: ({ filename }) => (filename.split(/[/\\]/).includes('node_modules') ? undefined : true) },
	kit: {
		adapter: adapter(),
		csrf: { trustedOrigins: ['*'] },
		// Nomi's own design system, used straight from the web app so the desk looks and behaves the same.
		alias: { $ds: '../frontend-new/src/lib/ds' },
	},
};
