<script lang="ts">
	import { resolve } from '$app/paths';
	import type { SvelteSet } from 'svelte/reactivity';
	import ListRow from '#lib/ListRow.svelte';
	import SpecimenNames from '#lib/SpecimenNames.svelte';
	import Time from '#lib/Time.svelte';
	import { formatAssayWithMultiplexing, formatLabel } from '#lib/format.ts';
	import type { ChromiumDatasetUi, ProjectCompact } from 'cellnoor-client/cellnoor-types.ts';

	let {
		datasets,
		projects,
		selected
	}: {
		datasets: ChromiumDatasetUi[];
		projects: Map<string, ProjectCompact>;
		selected: SvelteSet<string>;
	} = $props();
</script>

<ul class="divided">
	{#each datasets as ds (ds.id)}
		{const { id, species, project_id } = $derived(ds)}
		{const project = $derived(projects.get(project_id))}
		<ListRow
			title={ds.name}
			href={resolve(`/(app)/chromium-datasets/details?ids=${id}`)}
			subtitle={project?.name}
			subtitleHref={project && resolve('/(app)/projects/[id]', { id: project_id })}
			bind:checked={
				() => selected.has(id), (checked) => (checked ? selected.add(id) : selected.delete(id))
			}
		>
			<SpecimenNames names={ds.specimen_names} />
			<div class="muted">
				{formatAssayWithMultiplexing({
					name: ds.assay_name,
					sample_multiplexing: ds.assay_sample_multiplexing
				})} · <i>{formatLabel(species)}</i> · Delivered
				<Time datetime={ds.delivered_at} />
			</div>
		</ListRow>
	{/each}
</ul>
