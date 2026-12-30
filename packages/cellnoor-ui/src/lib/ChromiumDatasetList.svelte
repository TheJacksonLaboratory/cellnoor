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

	// Dataset names are taken from the paths of the delivery folders. These have the form {LIBRARY_IDS}_{SPECIMEN_NAME}, where {SPECIMEN_NAME} has a higher probability of being user-identifiable. As such, we omit the noisy library ID.
	// TODO: write a test for this
	function cleanDatasetName(datasetName: string) {
		return datasetName.split('_').slice(1).join('_');
	}
</script>

<ul class="divided">
	{#each datasets as ds (ds.id)}
		{const { id, species, project_id } = $derived(ds)}
		{const project = $derived(projects.get(project_id))}
		<!-- Datasets  -->
		<ListRow
			title={cleanDatasetName(ds.name)}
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
