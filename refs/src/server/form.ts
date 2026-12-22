export type FormReader = { text: (name: string) => string; list: (name: string) => string[] };

export async function readForm(request: Request): Promise<FormReader> {
	const form = await request.formData();
	const textOf = (value: FormDataEntryValue | null) => (typeof value === 'string' ? value : '');
	return { text: (name) => textOf(form.get(name)), list: (name) => form.getAll(name).map(textOf).filter(Boolean) };
}
