class HelpDraft {
	text = $state('');

	take(): string {
		const { text } = this;
		this.text = '';
		return text;
	}
}

export const helpDraft = new HelpDraft();
