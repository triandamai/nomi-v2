import adapterNode from '@sveltejs/adapter-node';

export default {
	compilerOptions: { runes: ({ filename }) => (filename.split(/[/\\]/).includes('node_modules') ? undefined : true) },
	kit: {
		adapter: adapterNode(),
		files: { lib: '../frontend-new/src/lib' },
		alias: { $refs: 'src/lib', $server: 'src/server' },
	},
};
