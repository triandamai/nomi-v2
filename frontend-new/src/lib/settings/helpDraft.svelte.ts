type Draft = { text: string; project: { id: string; name: string } | null };

const EMPTY: Draft = { text: '', project: null };

class HelpDraft {
	#draft = $state.raw<Draft>(EMPTY);

	fill(draft: Draft) {
		this.#draft = draft;
	}

	take(): Draft {
		const draft = this.#draft;
		this.#draft = EMPTY;
		return draft;
	}
}

export const helpDraft = new HelpDraft();
