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
		summary: 'The slide\'s speaker notes or the scene\'s script, under it; one without any says so.',
		use: ['Under the slide in Presentation Studio, and under the video in Video Maker Studio, where the label names the scene ("Scene 3 · Pre-order · 5s").'],
		content: ['The notes as Sora wrote them, in the slide\'s or scene\'s own words.'],
		accessibility: ['A region named by its label: Speaker notes, or the scene.'],
		related: ['studio/SlideNav.svelte'],
	},
	{
		file: 'studio/StudioSceneRow.svelte',
		summary: 'A scene in the video\'s list: when it starts, its name and how long it runs, the current one marked.',
		use: ['The scene list down the side of Video Maker Studio; picking one moves the video to its start.'],
		avoid: ['Slides: use the slide thumb.'],
		content: ['Times in mono as the player shows them ("00:07"), lengths in seconds ("5s"). The name is the one Sora gave the scene, or its id written out.'],
		accessibility: ['A button named "Scene 3: Pre-order, at 00:07, 5s", with aria-current on the scene playing.'],
		related: ['studio/StudioPlayerControls.svelte', 'studio/StudioNotes.svelte'],
	},
	{
		file: 'studio/StudioPlayerControls.svelte',
		summary: 'The video\'s scrubber, made of its scenes, over play or pause, play from the start, where it is, its size and rate, and full screen.',
		use: ['Under the video in Video Maker Studio.'],
		content: ['"00:07 / 00:12" and "1080p · 30 fps", in mono.'],
		accessibility: ['The scrubber is a range input named Position in the video, read as "00:07 of 00:12", moved with the arrow keys. Every button is named.'],
		related: ['studio/StudioSceneRow.svelte'],
	},
] satisfies ComponentDoc[];
