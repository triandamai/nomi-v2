import { m } from '$lib/paraglide/messages';

export type FaqItem = {
	id: string;
	question: string;
	answer: string;
};

export function waitlistFaqItems(date: string): FaqItem[] {
	return [
		{ id: 'apps', question: m.waitlist_faq_1_q(), answer: m.waitlist_faq_1_a() },
		{ id: 'coding', question: m.waitlist_faq_2_q(), answer: m.waitlist_faq_2_a() },
		{ id: 'ownership', question: m.waitlist_faq_3_q(), answer: m.waitlist_faq_3_a() },
		{ id: 'crew', question: m.waitlist_faq_4_q(), answer: m.waitlist_faq_4_a() },
		{ id: 'launch', question: m.waitlist_faq_5_q(), answer: m.waitlist_faq_5_a({ date }) },
	];
}
