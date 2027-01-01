import type { Component } from 'svelte';
import { BookOpen, ChartColumn, Compass, FileText, Lightbulb, MessageSquareText, PenLine, Rocket, Star, Target, Users, Wallet, type LucideProps } from '@lucide/svelte';
import type { LearnIconName } from '$lib/domain/learn';

export const LEARN_ICON: Record<LearnIconName, { label: string; icon: Component<LucideProps> }> = {
	page: { label: 'Page', icon: FileText },
	prompt: { label: 'Prompt', icon: MessageSquareText },
	playbook: { label: 'Playbook', icon: BookOpen },
	guide: { label: 'Guide', icon: Compass },
	idea: { label: 'Idea', icon: Lightbulb },
	target: { label: 'Target', icon: Target },
	rocket: { label: 'Launch', icon: Rocket },
	chart: { label: 'Chart', icon: ChartColumn },
	people: { label: 'People', icon: Users },
	money: { label: 'Money', icon: Wallet },
	writing: { label: 'Writing', icon: PenLine },
	star: { label: 'Star', icon: Star },
};
