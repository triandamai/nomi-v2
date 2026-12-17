import { browser } from '$app/environment';
import { toasts } from '$lib/ds/overlays/toasts.svelte';

type SpeechRecognitionLike = {
	lang: string;
	interimResults: boolean;
	continuous: boolean;
	onresult: ((event: { results: ArrayLike<ArrayLike<{ transcript: string }>> }) => void) | null;
	onerror: (() => void) | null;
	onend: (() => void) | null;
	start: () => void;
	stop: () => void;
};

export class VoiceDictation {
	listening = $state(false);
	#recognition: SpeechRecognitionLike | null = null;

	toggle(onTranscript: (text: string) => void) {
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
				title: 'Voice input ready',
				detail: 'Speak in Bahasa Indonesia or English on a supported browser.',
			});
			return;
		}
		try {
			const rec = new Ctor();
			rec.lang = document.documentElement.lang === 'id' ? 'id-ID' : 'en-US';
			rec.interimResults = false;
			rec.continuous = false;
			rec.onresult = (event) => {
				const transcript = Array.from(event.results)
					.map((r) => r[0]?.transcript ?? '')
					.join(' ')
					.trim();
				if (transcript) onTranscript(transcript);
			};
			rec.onerror = () => {
				this.listening = false;
				toasts.show({
					kind: 'error',
					title: "Couldn't hear your microphone. Check mic permission and try again.",
				});
			};
			rec.onend = () => {
				this.listening = false;
			};
			this.#recognition = rec;
			this.listening = true;
			rec.start();
		} catch {
			this.listening = false;
			toasts.show({ kind: 'info', title: 'Voice input unavailable right now.' });
		}
	}

	stop() {
		try {
			this.#recognition?.stop();
		} catch {
			this.listening = false;
		}
		this.listening = false;
	}
}
