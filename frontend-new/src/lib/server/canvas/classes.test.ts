import { describe, expect, it } from 'vitest';
import { changeClasses, differs } from './classes';

const plain = { control: false, row: false };

describe('changing classes', () => {
	it('swaps one style and leaves the rest in place, in the same order', () => {
		expect(changeClasses('mt-4 text-lg font-bold text-muted-foreground', { size: '2xl' }, 'all', plain)).toBe('mt-4 text-2xl font-bold text-muted-foreground');
		expect(changeClasses('text-lg text-red-500 text-center', { color: 'primary' }, 'all', plain)).toBe('text-lg text-primary text-center');
	});

	it('tells a size, a colour and an alignment apart, though all start with text-', () => {
		expect(changeClasses('text-[13px] text-[#ff0000] text-balance text-left', { align: 'center' }, 'all', plain)).toBe('text-[13px] text-[#ff0000] text-balance text-center');
		expect(changeClasses('text-[13px] text-[#ff0000]', { size: 'sm' }, 'all', plain)).toBe('text-sm text-[#ff0000]');
		expect(changeClasses('text-[13px] text-[#ff0000]', { color: '#00ff00' }, 'all', plain)).toBe('text-[13px] text-[#00ff00]');
	});

	it('one change for every size takes the old ones for other sizes away', () => {
		expect(changeClasses('text-3xl md:text-5xl lg:text-6xl hover:underline', { size: '4xl' }, 'all', plain)).toBe('text-4xl hover:underline');
	});

	it('only the phone, or only larger screens', () => {
		expect(changeClasses('text-3xl md:text-5xl', { size: '2xl' }, 'phone', plain)).toBe('text-3xl md:text-5xl max-md:text-2xl');
		expect(changeClasses('text-3xl max-md:text-xl', { size: '2xl' }, 'phone', plain)).toBe('text-3xl max-md:text-2xl');
		expect(changeClasses('text-3xl md:text-5xl lg:text-6xl', { size: '4xl' }, 'large', plain)).toBe('text-3xl md:text-4xl');
	});

	it('makes every size the same again', () => {
		expect(changeClasses('text-3xl max-md:text-xl md:text-5xl p-4', { size: null }, 'all', plain)).toBe('text-3xl p-4');
	});

	it('a new background replaces a gradient, the dark one and the hover one', () => {
		expect(changeClasses('bg-gradient-to-r from-pink-500 to-red-500 dark:bg-zinc-900 hover:bg-pink-600 p-4', { background: 'primary' }, 'all', plain)).toBe('bg-primary p-4');
		expect(changeClasses('bg-cover', { background: '#0f766e' }, 'all', { control: true, row: false })).toBe('bg-cover bg-[#0f766e] hover:bg-[#0f766e]/90');
	});

	it('spacing between depends on how the part is laid out', () => {
		expect(changeClasses('flex gap-2', { gap: '6' }, 'all', { control: false, row: true })).toBe('flex gap-6');
		expect(changeClasses('space-y-2', { gap: '6' }, 'all', plain)).toBe('space-y-6');
	});

	it('keeps the border colour when the border gets thicker', () => {
		expect(changeClasses('border border-primary', { border: 'thick' }, 'all', plain)).toBe('border-2 border-primary');
	});

	it('hides a part and shows it again', () => {
		expect(changeClasses('flex p-4', { show: 'no' }, 'phone', plain)).toBe('flex p-4 max-md:hidden');
		expect(changeClasses('flex p-4 max-md:hidden', { show: 'yes' }, 'all', plain)).toBe('flex p-4');
	});

	it('keeps the lines of a long class as they are', () => {
		expect(changeClasses('mt-4\n\t\ttext-lg\n\t\tfont-bold', { size: '2xl', radius: 'lg' }, 'all', plain)).toBe('mt-4\n\t\ttext-2xl\n\t\tfont-bold rounded-lg');
	});

	it('says which styles differ by size', () => {
		expect(differs('text-3xl md:text-5xl p-4 max-md:p-2 hover:bg-primary')).toEqual(['size', 'padding']);
	});
});
