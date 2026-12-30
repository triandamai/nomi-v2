class Opening {
	text = $state.raw<string | null>(null);
	draft = $state('');
}

export const opening = new Opening();
