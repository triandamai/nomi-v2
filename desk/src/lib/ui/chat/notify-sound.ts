import { browser } from '$app/environment';
import type { ChatSoundPreset } from '$lib/domain/types';

let ctx: AudioContext | null = null;
let unlocked = false;
let lastPlayedAt = 0;

function getAudioContext(): AudioContext | null {
	if (!browser) return null;
	if (!ctx) {
		const Ctor = window.AudioContext || (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
		if (!Ctor) return null;
		ctx = new Ctor();
	}
	return ctx;
}

export function installAudioUnlock(): () => void {
	if (!browser || unlocked) return () => {};
	const unlock = () => {
		const ac = getAudioContext();
		if (ac && ac.state === 'suspended') {
			void ac.resume().catch(() => {});
		}
		unlocked = true;
		window.removeEventListener('pointerdown', unlock);
		window.removeEventListener('keydown', unlock);
	};
	window.addEventListener('pointerdown', unlock, { passive: true });
	window.addEventListener('keydown', unlock, { passive: true });
	return () => {
		window.removeEventListener('pointerdown', unlock);
		window.removeEventListener('keydown', unlock);
	};
}

function tone(ac: AudioContext, freq: number, startOffset: number, duration: number, peakGain: number, type: OscillatorType = 'sine', endFreq?: number) {
	const t0 = ac.currentTime + startOffset;
	const osc = ac.createOscillator();
	const gain = ac.createGain();
	osc.type = type;
	osc.frequency.setValueAtTime(freq, t0);
	if (endFreq !== undefined) {
		osc.frequency.exponentialRampToValueAtTime(endFreq, t0 + duration);
	}
	gain.gain.setValueAtTime(0.0001, t0);
	gain.gain.linearRampToValueAtTime(peakGain, t0 + 0.008);
	gain.gain.exponentialRampToValueAtTime(0.0001, t0 + duration);
	osc.connect(gain);
	gain.connect(ac.destination);
	osc.start(t0);
	osc.stop(t0 + duration + 0.02);
}

/**
 * Plays a crisp synthesized notification sound (Web Audio API, zero external files).
 * Rate-limited to 1.8s between alerts unless `force: true` (for Settings preview).
 */
export function playNotificationSound(preset: ChatSoundPreset, opts: { force?: boolean } = {}): boolean {
	if (!browser || preset === 'off') return false;
	const now = Date.now();
	if (!opts.force && now - lastPlayedAt < 1800) return false;

	const ac = getAudioContext();
	if (!ac) return false;
	if (ac.state === 'suspended') {
		void ac.resume().catch(() => {});
	}
	lastPlayedAt = now;

	try {
		if (preset === 'knock') {
			// Slack-inspired warm double woodblock knock
			tone(ac, 520, 0, 0.075, 0.22, 'triangle', 340);
			tone(ac, 780, 0.085, 0.095, 0.26, 'triangle', 560);
		} else if (preset === 'chime') {
			// Gentle two-note harmonic bell
			tone(ac, 784, 0, 0.16, 0.16, 'sine');
			tone(ac, 1046.5, 0.1, 0.24, 0.18, 'sine');
		} else if (preset === 'pop') {
			// Crisp upward bubble pop
			tone(ac, 420, 0, 0.09, 0.22, 'sine', 960);
		}
		return true;
	} catch {
		return false;
	}
}

export function playRingTone(): boolean {
	if (!browser) return false;
	const ac = getAudioContext();
	if (!ac) return false;
	if (ac.state === 'suspended') void ac.resume().catch(() => {});
	try {
		for (const at of [0, 0.42]) {
			tone(ac, 660, at, 0.16, 0.18, 'sine');
			tone(ac, 880, at + 0.17, 0.2, 0.18, 'sine');
		}
		return true;
	} catch {
		return false;
	}
}
