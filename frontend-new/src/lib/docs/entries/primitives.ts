import type { ComponentDoc } from '../types';

export default [
	{
		file: 'primitives/Card.svelte',
		summary: 'Elevated neutral surface using 3-layer alpha shadows and concentric corner radii.',
		use: ['Grouping related project, settings, or summary content without heavy solid borders.'],
		avoid: ['Ambient aura heroes or active streaming rims: use GradientSurface.'],
		related: ['primitives/GradientSurface.svelte', 'primitives/Divider.svelte'],
	},
	{
		file: 'primitives/GradientSurface.svelte',
		summary: 'Signature Nomi Aura OKLab/OKLCH pastel mesh surface or active agentic conic-gradient halo.',
		use: ['Auth and empty-state backdrops (aura), subtle workspace washes (aura-subtle), and live streaming composer rims (active-ring).'],
		avoid: ['Standard neutral content cards: use Card.'],
		related: ['primitives/Card.svelte'],
	},
	{
		file: 'primitives/Badge.svelte',
		summary: 'Sentence-case status or category pill pairing color with a dot or icon at 12px minimum.',
		use: ['Live, building, warning, or error status indicators and compact metadata tags.'],
		avoid: ['Clickable actions or filters: use Button or Chip.'],
		related: ['actions/Button.svelte', 'inputs/Chip.svelte'],
	},
	{
		file: 'primitives/Divider.svelte',
		summary: 'Subtle translucent separator reserved for when generous proximity spacing alone is not enough.',
		use: ['Separating dense adjacent regions where whitespace cannot carry the boundary.'],
		avoid: ['Between ordinary groups: prefer 2x spacing gaps first.'],
		related: ['primitives/Card.svelte'],
	},
	{
		file: 'primitives/Skeleton.svelte',
		summary: 'Calm OKLab shimmer placeholder matching final layout geometry and pausing under reduced motion.',
		use: ['Loading states for text lines, cards, and avatars.'],
		avoid: ['Actions with known steps: show real progress words instead.'],
		related: ['primitives/Card.svelte'],
	},
] satisfies ComponentDoc[];
