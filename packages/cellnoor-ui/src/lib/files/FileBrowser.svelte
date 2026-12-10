<script lang="ts">
	import FileExplorer from './FileExplorer.svelte';
	import FileViewer from './FileViewer.svelte';
	import { leaves, type FileNode } from './file-tree.ts';

	let {
		datasets,
		selected,
		href
	}: {
		datasets: { id: string; name: string; files: FileNode[] }[];
		selected: string | null;
		href: (datasetId: string, path: string) => string;
	} = $props();

	const files = $derived(
		datasets.flatMap((dataset) => leaves(dataset.files).map((file) => ({ dataset, file })))
	);

	const current = $derived(
		files.find(({ dataset, file }) => `${dataset.id}/${file.path}` === selected) ??
			files.find(({ dataset, file }) => dataset === datasets[0] && file.parsed_contents) ??
			files[0]
	);
</script>

{#if current}
	{const { dataset, file } = $derived(current)}
	<div class="file-browser">
		<div class="tree">
			<FileExplorer {datasets} current={{ datasetId: dataset.id, path: file.path }} {href} />
		</div>
		<div class="viewer">
			{#key `${dataset.id}/${file.path}`}
				<FileViewer datasetName={dataset.name} {file} />
			{/key}
		</div>
	</div>
{:else}
	<p class="muted">These datasets have no files.</p>
{/if}

<style>
	.file-browser {
		--height: max(40rem, 80dvh);

		display: flex;
		flex-wrap: wrap;
		overflow: hidden;
		border: 1px solid var(--color-border);
		border-radius: var(--radius);
	}

	.tree {
		flex: 0 1 20rem;
		min-inline-size: 15rem;
		max-block-size: var(--height);
		overflow: auto;
		border-inline-end: 1px solid var(--color-border);
	}

	.viewer {
		flex: 1 1 30rem;
		min-inline-size: 0;
		block-size: var(--height);
	}
</style>
