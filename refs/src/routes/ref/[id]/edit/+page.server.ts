import { error, fail, redirect } from '@sveltejs/kit';
import { readForm, type FormReader } from '$server/form';
import { openRef, saveRef, type RefEdit } from '$server/refs';
import type { Actions, PageServerLoad } from './$types';

const editFrom = (form: FormReader): RefEdit => ({
	title: form.text('title'),
	take: form.text('take'),
	skip: form.text('skip'),
	kind: form.text('kind'),
	folder: form.text('folder'),
	subject: form.text('subject'),
	character: form.text('character'),
	styles: form.list('styles'),
	topics: form.list('topics'),
	moves: form.list('moves'),
	uses: form.list('uses'),
	readable: form.text('readable'),
	note: form.text('note'),
});

export const load: PageServerLoad = async ({ params }) => {
	const ref = await openRef(params.id);
	if (!ref) error(404, 'There is no design here.');
	return { ref };
};

export const actions: Actions = {
	default: async ({ params, request, locals }) => {
		if (!(await openRef(params.id))) error(404, 'There is no design here.');
		const edit = editFrom(await readForm(request));
		const problem = await saveRef(params.id, edit, locals.person!.id);
		if (problem) return fail(400, { edit, problem });
		redirect(303, `/ref/${params.id}`);
	},
};
