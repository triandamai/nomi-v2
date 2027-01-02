import { m } from '$lib/paraglide/messages';

const files = import.meta.glob<string>('./templates/*.webp', { eager: true, query: '?url', import: 'default' });

export type TemplateKey = 'till' | 'shop' | 'event' | 'booking' | 'invoice' | 'portfolio';
export type AppTemplate = { key: TemplateKey; label: string; kind: string; prompt: string; picture: string };

const picture = (key: TemplateKey): string => files[`./templates/${key}.webp`];

export const appTemplates = (): AppTemplate[] => [
	{ key: 'till', label: m.home_template_till_label(), kind: m.home_template_kind_food(), prompt: m.home_example_till_prompt(), picture: picture('till') },
	{ key: 'event', label: m.home_template_event_label(), kind: m.home_template_kind_event(), prompt: m.home_template_event_prompt(), picture: picture('event') },
	{ key: 'booking', label: m.home_template_booking_label(), kind: m.home_template_kind_services(), prompt: m.home_example_booking_prompt(), picture: picture('booking') },
	{ key: 'shop', label: m.home_template_shop_label(), kind: m.home_template_kind_shop(), prompt: m.home_template_shop_prompt(), picture: picture('shop') },
	{ key: 'portfolio', label: m.home_template_portfolio_label(), kind: m.home_template_kind_portfolio(), prompt: m.home_template_portfolio_prompt(), picture: picture('portfolio') },
	{ key: 'invoice', label: m.home_template_invoice_label(), kind: m.home_template_kind_finance(), prompt: m.home_example_invoice_prompt(), picture: picture('invoice') },
];
