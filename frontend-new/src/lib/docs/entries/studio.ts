import type { ComponentDoc } from '../types';

// Presentation Studio and Video Maker Studio: where a deck or a video Sora made is looked at, changed
// with her and taken away (Design System / Sora Studio → Deck & video).

export default [
	{
		file: 'studio/StudioHeader.svelte',
		summary: 'What is open in a studio, over its view: the title and its line, then the actions at the end.',
		use: ['The top of Presentation Studio (Present, Export, Approve) and Video Maker Studio (Export MP4, Approve).'],
		avoid: ['A page\'s own header: use the page header.'],
		content: ['The line says how big it is and which version: "12 slides · version 4".'],
		accessibility: ['The title is the page\'s heading.'],
		related: ['studio/SlideThumb.svelte', 'studio/SlideNav.svelte'],
	},
	{
		file: 'studio/SlideThumb.svelte',
		summary: 'A slide in the deck\'s list: its number and the slide itself, the current one marked.',
		use: ['The slide list down the side of Presentation Studio, or the strip under the slide on a phone.'],
		avoid: ['Anything that isn\'t a slide of the deck open.'],
		accessibility: ['A button named "Slide 3: The menu", with aria-current on the slide shown.'],
		related: ['studio/SlideNav.svelte'],
	},
	{
		file: 'studio/SlideNav.svelte',
		summary: 'The previous and next slide around where the deck is ("3 / 12").',
		use: ['Under the slide in Presentation Studio.'],
		accessibility: ['Each arrow is named and turns off at the deck\'s ends.'],
		related: ['studio/SlideThumb.svelte'],
	},
	{
		file: 'studio/StudioNotes.svelte',
		summary: 'The slide\'s speaker notes, under it; a slide without any says so.',
		use: ['Under the slide in Presentation Studio.'],
		content: ['The notes as Sora wrote them, in the slide\'s own words.'],
		accessibility: ['A region named Speaker notes.'],
		related: ['studio/SlideNav.svelte'],
	},
] satisfies ComponentDoc[];
