import { m } from '$lib/paraglide/messages';

export type AppExample = { key: 'till' | 'booking' | 'invoice' | 'catalogue'; label: string; prompt: string };

export const appExamples = (): AppExample[] => [
	{ key: 'till', label: m.home_example_till_label(), prompt: m.home_example_till_prompt() },
	{ key: 'booking', label: m.home_example_booking_label(), prompt: m.home_example_booking_prompt() },
	{ key: 'invoice', label: m.home_example_invoice_label(), prompt: m.home_example_invoice_prompt() },
	{ key: 'catalogue', label: m.home_example_catalogue_label(), prompt: m.home_example_catalogue_prompt() },
];
