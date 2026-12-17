import { initialAnswer, isAnswered, type ClarifyAnswer, type ClarifyQuestion } from '$lib/ds/chat/clarify';

export type ClarifyProgress = {
	step: number;
	answers: ClarifyAnswer[];
	skipped: boolean[];
};

export function startProgress(questions: ClarifyQuestion[]): ClarifyProgress {
	return {
		step: 0,
		answers: questions.map((question) => initialAnswer(question)),
		skipped: questions.map(() => false),
	};
}

export function answerText(question: ClarifyQuestion, answer: ClarifyAnswer): string {
	if (!answer) return '';
	if ('other' in answer) return answer.other.trim();
	if ('choices' in answer) {
		return answer.choices.map((choice) => question.options[choice]?.title ?? '').join(', ');
	}
	return question.options[answer.choice]?.title ?? '';
}

export { isAnswered };
