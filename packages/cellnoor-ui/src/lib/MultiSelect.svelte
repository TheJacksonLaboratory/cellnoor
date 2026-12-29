<script lang="ts">
	import { Combobox } from 'bits-ui';
	import Check from '@lucide/svelte/icons/check';
	import ChevronDown from '@lucide/svelte/icons/chevron-down';
	import SelectedValues from './SelectedValues.svelte';

	let {
		name,
		label,
		options,
		value = $bindable(),
		emptyText = 'No matching options',
		onValueChange,
		onsearch
	}: {
		name?: string;
		label: string;
		options: Map<string, string>;
		value: string[];
		emptyText?: string;
		onValueChange?: (value: string[]) => void;
		onsearch?: (term: string) => void;
	} = $props();

	const id = $props.id();

	let searchValue = $state('');

	const filteredOptions = $derived(
		[...options].filter(
			([, optText]) => onsearch || optText.toLowerCase().includes(searchValue.toLowerCase())
		)
	);
</script>

<div class="field">
	<label class="label" for={id}>{label}</label>
	<SelectedValues bind:values={value} {options} onchange={() => onValueChange?.(value)} />
	<Combobox.Root {name} type="multiple" bind:value {onValueChange}>
		<div class="control">
			<Combobox.Input
				{id}
				autocomplete="off"
				class="input"
				oninput={(e) => {
					searchValue = e.currentTarget.value;
					onsearch?.(searchValue);
				}}
			/>
			<Combobox.Trigger class="button" aria-label="Show {label} options">
				<ChevronDown size="1em" />
			</Combobox.Trigger>
		</div>
		<Combobox.Portal>
			<!-- bits-ui copies the z-index into the element it uses to position the dropdown, so we set this z-index to make sure the dropdown is on top of everything else -->
			<Combobox.Content
				class="card menu"
				style="inline-size: var(--bits-combobox-anchor-width); z-index: 1"
			>
				{#each filteredOptions as [optValue, optText] (optValue)}
					<Combobox.Item class="menu-item" value={optValue} label={optText}>
						{#snippet children({ selected })}
							{optText}
							{#if selected}
								<Check size="1em" />
							{/if}
						{/snippet}
					</Combobox.Item>
				{:else}
					<div class="empty muted">{emptyText}</div>
				{/each}
			</Combobox.Content>
		</Combobox.Portal>
	</Combobox.Root>
</div>

<style>
	.control {
		display: grid;
		grid-template-columns: 1fr auto;
		gap: var(--space-xs);
	}

	.empty {
		padding: var(--space-sm);
	}
</style>
