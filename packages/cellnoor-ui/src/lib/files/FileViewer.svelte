<script lang="ts">
	import type { Snippet } from 'svelte';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import Download from '@lucide/svelte/icons/download';
	import ExternalLink from '@lucide/svelte/icons/external-link';
	import DataTable from '../table/DataTable.svelte';
	import { csvTable } from './csv-table.ts';
	import type { FileLeaf } from './file-tree.ts';

	let { datasetName, file }: { datasetName: string; file: FileLeaf } = $props();

	const segments = $derived([datasetName, ...file.path.split('/')]);
	const isHtml = $derived(/\.html?$/i.test(file.name));
	const parsed = $derived(file.parsed_contents);
	const table = $derived(parsed && csvTable(parsed));
</script>

{#snippet header(search?: Snippet)}
	<header>
		<p title={segments.join(' / ')}>
			<span class="muted">{segments.slice(0, -1).join(' / ')} /</span>
			<strong>{file.name}</strong>
		</p>
		<div class="cluster">
			{@render search?.()}
			{#if isHtml}
				<a class="button" href={file.raw_file_link} rel="external" target="_blank">
					<ExternalLink size="1rem" aria-hidden="true" />Open in new tab
				</a>
			{:else}
				<a class="button" href={file.raw_file_link} rel="external" download>
					<Download size="1rem" aria-hidden="true" />Download
				</a>
			{/if}
		</div>
	</header>
{/snippet}

{#snippet json(value: object)}
	<ul>
		{#each Object.entries(value) as [key, child] (key)}
			<li>
				{#if child !== null && typeof child === 'object'}
					<details>
						<summary>
							<ChevronRight class="chevron" size="1em" aria-hidden="true" />
							<span class="key">{key}</span>
							<span class="muted">{Array.isArray(child) ? `[${child.length}]` : '{…}'}</span>
						</summary>
						{@render json(child)}
					</details>
				{:else}
					<span class="key">{key}:</span>
					{JSON.stringify(child)}
				{/if}
			</li>
		{/each}
	</ul>
{/snippet}

<div class="file-viewer">
	{#if table}
		<DataTable label={file.name} rows={table.rows} columns={table.columns} fill>
			{#snippet toolbar(search)}
				{@render header(search)}
			{/snippet}
		</DataTable>
	{:else}
		{@render header()}
		{#if isHtml}
			<iframe class="body" src={file.raw_file_link} title={file.name}></iframe>
		{:else}
			<div class="body">
				{#if parsed?.format === 'json'}
					{@render json(parsed.data)}
				{:else}
					<p class="muted">No preview for this file.</p>
				{/if}
			</div>
		{/if}
	{/if}
</div>

<style>
	.file-viewer {
		display: flex;
		flex-direction: column;
		block-size: 100%;
		min-inline-size: 0;
	}

	header {
		display: flex;
		flex: none;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-md);
		min-block-size: 3.5rem;
		padding: var(--space-sm) var(--space-md);
		border-block-end: 1px solid var(--color-border);

		p {
			margin: 0;
			min-inline-size: 0;
			overflow: hidden;
			text-overflow: ellipsis;
			white-space: nowrap;
		}

		.cluster {
			flex: none;
		}
	}

	.body {
		flex: 1;
		min-block-size: 0;
		overflow: auto;
		border: none;

		> p,
		> ul {
			margin: 0;
			padding: var(--space-md);
		}

		> ul {
			font-family: ui-monospace, monospace;
			font-size: var(--text-sm);
		}
	}

	ul ul {
		margin: 0;
		padding-inline-start: var(--space-md);
	}

	ul {
		list-style: none;
	}

	/* Lines leaf keys up with branch keys, past the chevron */
	li:not(:has(> details)) {
		padding-inline-start: calc(1em + var(--space-xs));
	}

	summary {
		display: flex;
		align-items: center;
		gap: var(--space-xs);
		list-style: none;
		cursor: pointer;

		&::-webkit-details-marker {
			display: none;
		}
	}

	details[open] > summary > :global(.chevron) {
		rotate: 90deg;
	}

	.key {
		color: var(--color-muted);
	}
</style>
