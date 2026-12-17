<script lang="ts" generics="T">
	import type { Snippet } from 'svelte';
	import type { Column } from './columns.ts';
	import SearchInput from './SearchInput.svelte';

	let {
		label,
		rows,
		columns,
		fill = false,
		toolbar,
		actions
	}: {
		label: string;
		rows: T[];
		columns: Column<T>[];
		fill?: boolean;
		toolbar?: Snippet<[Snippet]>;
		actions?: Snippet<[T]>;
	} = $props();

	let query = $state('');

	const cells = $derived(rows.map((row) => columns.map((c) => c.text(row) ?? '')));
	const searchable = $derived(cells.map((texts) => texts.join('\n').toLowerCase()));
	const needle = $derived(query.trim().toLowerCase());
	const visible = $derived(searchable.map((text) => text.includes(needle)));
	const shown = $derived(visible.filter(Boolean).length);
</script>

{#snippet search()}
	<SearchInput
		bind:value={query}
		label="Filter {label.toLowerCase()}"
		{shown}
		total={rows.length}
	/>
{/snippet}

<div class={['data-table', { fill }]}>
	{#if toolbar}
		{@render toolbar(search)}
	{:else}
		<div class="cluster">{@render search()}</div>
	{/if}

	<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
	<div class="scroller table-container" role="region" aria-label={label} tabindex="0">
		<table>
			<thead>
				<tr>
					{#each columns as column (column)}
						<th scope="col" class={{ numeric: column.numeric, long: column.label.length > 24 }}>
							{column.label}
						</th>
					{/each}
					{#if actions}
						<th scope="col"><span class="visually-hidden">Actions</span></th>
					{/if}
				</tr>
			</thead>
			<tbody>
				{#each rows as row, i (i)}
					<tr class={{ filtered: !visible[i] }}>
						{#each columns as column, j (column)}
							{const text = $derived(cells[i][j])}
							{const href = $derived(text ? column.href?.(row) : undefined)}
							<svelte:element
								this={j === 0 ? 'th' : 'td'}
								scope={j === 0 ? 'row' : undefined}
								class={{ numeric: column.numeric, wrap: column.wrap }}
							>
								{#if href}
									<a {href}>{text}</a>
								{:else if column.italic}
									<i>{text}</i>
								{:else}
									{text}
								{/if}
							</svelte:element>
						{/each}
						{#if actions}
							<td>{@render actions(row)}</td>
						{/if}
					</tr>
				{/each}
			</tbody>
		</table>
		{#if needle && !shown}
			<p class="muted">No rows match “{query.trim()}”.</p>
		{/if}
	</div>
</div>

<style>
	.data-table {
		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
	}

	.scroller {
		max-block-size: var(--visible-block-size);
		container-type: scroll-state;
		/* Keeps the sticky cells' z-indexes inside the table, so they can't cover dropdowns */
		isolation: isolate;

		/* Inside the box, so a container that clips its edges can't hide it */
		&:focus-visible {
			outline-offset: -2px;
		}
	}

	.fill {
		block-size: 100%;
		gap: 0;

		.scroller {
			flex: 1;
			inline-size: auto;
			min-block-size: 0;
			max-block-size: none;
			border: none;
			border-radius: 0;
		}

		table {
			min-inline-size: 100%;
		}
	}

	thead {
		position: sticky;
		inset-block-start: 0;
		z-index: 2;
	}

	thead th {
		vertical-align: bottom;
	}

	tr > :first-child {
		position: sticky;
		inset-inline-start: 0;
		z-index: 1;
	}

	tbody tr:not(:hover) > :first-child {
		background: white;
	}

	thead tr > :first-child {
		z-index: 3;
	}

	@container scroll-state(scrollable: inline-start) {
		tr > :first-child {
			box-shadow: 1px 0 0 var(--color-border);
		}
	}

	.numeric {
		text-align: end;
		font-variant-numeric: tabular-nums;
	}

	.long {
		inline-size: 9rem;
		white-space: normal;
	}

	.wrap {
		min-inline-size: 12rem;
		white-space: normal;
		overflow-wrap: anywhere;
	}

	.filtered {
		visibility: collapse;
	}

	p {
		margin: 0;
		padding: var(--space-sm) var(--space-md);
	}
</style>
