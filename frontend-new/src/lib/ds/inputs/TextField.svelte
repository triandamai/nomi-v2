<script lang="ts">
	import { CircleAlert } from '@lucide/svelte';
	import Icon from '../foundations/Icon.svelte';

	type Props = {
		label: string;
		value?: string;
		helper?: string;
		smallHelper?: boolean;
		error?: string;
		placeholder?: string;
		mono?: boolean;
		disabled?: boolean;
		required?: boolean;
		type?: 'text' | 'email' | 'url' | 'password';
		inputmode?: 'text' | 'numeric' | 'email' | 'url' | 'tel';
		name?: string;
		autocomplete?: HTMLInputElement['autocomplete'];
		oninput?: (value: string) => void;
		'data-focus'?: boolean;
	};
	let {
		label,
		value = $bindable(''),
		helper,
		smallHelper = false,
		error,
		placeholder,
		mono = false,
		disabled = false,
		required = false,
		type = 'text',
		inputmode,
		name,
		autocomplete,
		oninput,
		'data-focus': showFocus = false,
	}: Props = $props();

	const id = $props.id();
	const note = $derived(error ?? helper);
</script>

<div class={['flex w-full flex-col gap-1.5', disabled && 'opacity-50']}>
	<label for={id} class="text-ui font-medium text-text">{label}</label>
	<div
		data-focus={showFocus || undefined}
		class={[
			'flex h-10 w-full items-center gap-2 rounded-sm bg-surface px-3 shadow-card transition-surface focus-within:shadow-focus data-focus:shadow-focus',
			error ? 'outline outline-danger -outline-offset-1' : '',
		]}
	>
		<input
			{id}
			{type}
			{inputmode}
			{name}
			{placeholder}
			{disabled}
			{required}
			{autocomplete}
			bind:value
			oninput={() => oninput?.(value)}
			aria-invalid={error ? 'true' : undefined}
			aria-describedby={note ? `${id}-note` : undefined}
			class={['min-w-0 flex-1 bg-transparent text-phone sm:text-ui caret-accent outline-none placeholder:text-text-3 disabled:text-text-3', mono ? 'font-mono' : 'font-sans', 'text-text']}
		/>
		{#if error}<span class="inline-flex text-danger"><Icon icon={CircleAlert} size={14} /></span>{/if}
	</div>
	{#if note}
		<p id="{id}-note" class={[smallHelper && !error ? 'text-micro' : 'text-caption', error ? 'text-danger' : 'text-text-3']}>{note}</p>
	{/if}
</div>
