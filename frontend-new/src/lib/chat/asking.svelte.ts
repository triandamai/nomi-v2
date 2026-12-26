type Question = { multiple?: boolean; options: { title: string }[] };

export class Asking<Q extends Question = Question> {
	step = $state(0);
	parked = $state(false);
	#picked = $state<string[][]>([]);
	#typed = $state<string[]>([]);
	current: Q;
	last: boolean;
	ready: boolean;
	answers: string[][];

	constructor(readonly questions: Q[]) {
		this.#picked = questions.map(() => []);
		this.#typed = questions.map(() => '');
		this.answers = $derived(questions.map((_, index) => [...this.#picked[index], this.#typed[index].trim()].filter(Boolean)));
		this.current = $derived(questions[this.step]);
		this.last = $derived(this.step === questions.length - 1);
		this.ready = $derived(this.answers[this.step].length > 0);
	}

	get picked(): string[] {
		return this.#picked[this.step];
	}

	get typed(): string {
		return this.#typed[this.step];
	}

	set typed(text: string) {
		this.#typed[this.step] = text;
		if (text.trim() && !this.current.multiple) this.#picked[this.step] = [];
	}

	pick(title: string): boolean {
		if (this.current.multiple) {
			const chosen = this.picked;
			this.#picked[this.step] = this.current.options.map((option) => option.title).filter((one) => chosen.includes(one) !== (one === title));
			return false;
		}
		this.#picked[this.step] = [title];
		this.#typed[this.step] = '';
		return this.next();
	}

	next(): boolean {
		if (!this.ready) return false;
		if (this.last) return true;
		this.step += 1;
		return false;
	}

	back() {
		this.step = Math.max(0, this.step - 1);
	}
}
