import { browser } from '$app/environment';
import { toasts } from '$lib/ds/overlays/toasts.svelte';
import {
	composeDictationDraft,
	extractSpeechTranscript,
	type SpeechResultListLike,
} from './voiceTranscript';

type SpeechRecognitionErrorLike = {
	error?: string;
};

type SpeechRecognitionResultEventLike = {
	results: SpeechResultListLike;
};

type SpeechRecognitionLike = {
	lang: string;
	interimResults: boolean;
	continuous: boolean;
	maxAlternatives?: number;
	onresult: ((event: SpeechRecognitionResultEventLike) => void) | null;
	onerror: ((event: SpeechRecognitionErrorLike) => void) | null;
	onend: (() => void) | null;
	start: () => void;
	stop: () => void;
	abort?: () => void;
};

function isCoarseTouchDevice(): boolean {
	if (!browser) return false;
	return (
		window.matchMedia('(pointer: coarse)').matches ||
		/Android|iPhone|iPad|iPod|Mobile/i.test(navigator.userAgent)
	);
}

export class VoiceDictation {
	listening = $state(false);
	#recognition: SpeechRecognitionLike | null = null;
	#sessionId = 0;

	toggle(baseDraft: string, onDraft: (nextDraft: string) => void) {
		if (!browser) return;
		if (this.listening && this.#recognition) {
			this.stop();
			return;
		}
		const win = window as unknown as {
			SpeechRecognition?: new () => SpeechRecognitionLike;
			webkitSpeechRecognition?: new () => SpeechRecognitionLike;
		};
		const Ctor = win.SpeechRecognition ?? win.webkitSpeechRecognition;
		if (!Ctor) {
			toasts.show({
				kind: 'info',
				title: 'Voice input unavailable in this browser',
				detail: 'Try Chrome, Safari, or Edge to dictate in Bahasa Indonesia or English.',
			});
			return;
		}
		try {
			const sessionId = ++this.#sessionId;
			const rec = new Ctor();
			const baseSnapshot = baseDraft;
			let hadTranscript = false;

			rec.lang = document.documentElement.lang === 'id' ? 'id-ID' : 'en-US';
			rec.interimResults = true;
			rec.continuous = !isCoarseTouchDevice();
			if ('maxAlternatives' in rec) {
				rec.maxAlternatives = 1;
			}

			rec.onresult = (event) => {
				if (sessionId !== this.#sessionId) return;
				const spoken = extractSpeechTranscript(event.results);
				if (!spoken) return;
				hadTranscript = true;
				onDraft(composeDictationDraft(baseSnapshot, spoken));
			};

			rec.onerror = (event) => {
				if (sessionId !== this.#sessionId) return;
				const kind = event?.error ?? '';
				this.listening = false;
				this.#recognition = null;
				if (kind === 'aborted') return;
				if (kind === 'no-speech') {
					if (!hadTranscript) {
						toasts.show({
							kind: 'info',
							title: "Didn't catch anything. Tap the mic and try again.",
						});
					}
					return;
				}
				if (kind === 'not-allowed' || kind === 'service-not-allowed') {
					toasts.show({
						kind: 'error',
						title: 'Microphone access is blocked. Allow mic permission in your browser settings and try again.',
					});
					return;
				}
				if (kind === 'audio-capture') {
					toasts.show({
						kind: 'error',
						title: 'No microphone found. Check your audio input and try again.',
					});
					return;
				}
				if (kind === 'network') {
					toasts.show({
						kind: 'error',
						title: 'Voice input needs an internet connection right now. Try again in a moment.',
					});
					return;
				}
				toasts.show({
					kind: 'error',
					title: "Couldn't hear your microphone. Check mic permission and try again.",
				});
			};

			rec.onend = () => {
				if (sessionId !== this.#sessionId) return;
				this.listening = false;
				this.#recognition = null;
			};

			this.#recognition = rec;
			this.listening = true;
			rec.start();
		} catch {
			this.listening = false;
			this.#recognition = null;
			toasts.show({ kind: 'info', title: 'Voice input unavailable right now.' });
		}
	}

	stop() {
		const rec = this.#recognition;
		this.#sessionId += 1;
		this.#recognition = null;
		this.listening = false;
		if (!rec) return;
		try {
			rec.stop();
		} catch {
			return;
		}
	}

	abort() {
		const rec = this.#recognition;
		this.#sessionId += 1;
		this.#recognition = null;
		this.listening = false;
		if (!rec) return;
		try {
			if (rec.abort) rec.abort();
			else rec.stop();
		} catch {
			return;
		}
	}
}
