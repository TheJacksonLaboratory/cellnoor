<script lang="ts">
	import AppWindow from '@lucide/svelte/icons/app-window';
	import Braces from '@lucide/svelte/icons/braces';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import FileIcon from '@lucide/svelte/icons/file';
	import Folder from '@lucide/svelte/icons/folder';
	import Sheet from '@lucide/svelte/icons/sheet';
	import type { FileNode } from './file-tree.ts';

	let {
		datasets,
		current,
		href
	}: {
		datasets: { id: string; name: string; files: FileNode[] }[];
		current: { datasetId: string; path: string };
		href: (datasetId: string, path: string) => string;
	} = $props();

	const iconSize = '1rem';

	function fileIcon(name: string) {
		const extension = name.split('.').pop()?.toLowerCase();

		switch (extension) {
			case 'html':
			case 'htm':
				return AppWindow;
			case 'csv':
				return Sheet;
			case 'json':
				return Braces;
			default:
				return FileIcon;
		}
	}
</script>

<nav aria-label="Files">
	<ul>
		{#each datasets as dataset (dataset.id)}
			<li style:--depth={0}>
				<details open>
					<summary title={dataset.name}>
						<ChevronRight class="chevron" size={iconSize} aria-hidden="true" />
						<span class="name dataset">{dataset.name}</span>
					</summary>
					{@render nodes(dataset.id, dataset.files, 1)}
				</details>
			</li>
		{/each}
	</ul>
</nav>

{#snippet nodes(datasetId: string, files: FileNode[], depth: number)}
	<ul>
		{#each files as node (node.path)}
			<li style:--depth={depth}>
				{#if node.type === 'directory'}
					<details
						{@attach (folder) => {
							if (datasetId === current.datasetId && current.path.startsWith(`${node.path}/`)) {
								folder.open = true;
							}
						}}
					>
						<summary title={node.name}>
							<ChevronRight class="chevron" size={iconSize} aria-hidden="true" />
							<Folder size={iconSize} aria-hidden="true" />
							<span class="name">{node.name}</span>
						</summary>
						{@render nodes(datasetId, node.children, depth + 1)}
					</details>
				{:else}
					{const Icon = $derived(fileIcon(node.name))}
					<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
					<a
						href={href(datasetId, node.path)}
						title={node.name}
						aria-current={datasetId === current.datasetId && node.path === current.path
							? 'page'
							: undefined}
						data-sveltekit-replacestate
						data-sveltekit-reset="false"
					>
						<Icon size={iconSize} aria-hidden="true" />
						<span class="name">{node.name}</span>
					</a>
				{/if}
			</li>
		{/each}
	</ul>
{/snippet}

<style>
	nav {
		padding: var(--space-xs);
	}

	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	summary,
	a {
		display: flex;
		align-items: center;
		gap: var(--space-xs);
		min-block-size: 2rem;
		padding-inline: calc(var(--space-sm) + var(--depth) * var(--space-md)) var(--space-sm);
		border-radius: var(--radius);
		color: inherit;
		cursor: pointer;

		&:hover {
			background: var(--color-surface);
			text-decoration: none;
		}

		:global(svg) {
			flex: none;
			color: var(--color-muted);
		}
	}

	summary {
		list-style: none;

		&::-webkit-details-marker {
			display: none;
		}
	}

	details[open] > summary > :global(.chevron) {
		rotate: 90deg;
	}

	a {
		padding-inline-start: calc(
			var(--space-sm) + var(--depth) * var(--space-md) + 1rem + var(--space-xs)
		);

		&[aria-current] {
			background: var(--color-selected);
			font-weight: 500;
		}
	}

	.name {
		min-inline-size: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.dataset {
		font-weight: 500;
	}
</style>
