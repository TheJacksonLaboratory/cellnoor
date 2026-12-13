<script lang="ts">
	import { resolve } from '$app/paths';
	import type { SvelteSet } from 'svelte/reactivity';
	import ListRow from '#lib/ListRow.svelte';
	import Time from '#lib/Time.svelte';
	import { formatLabel } from '#lib/format.ts';
	import { specimenHref } from '#lib/details/columns.ts';
	import type { ProjectCompact, SpecimenCompact } from 'cellnoor-client/cellnoor-types.ts';

	let {
		specimens,
		projects,
		selected
	}: {
		specimens: SpecimenCompact[];
		projects: Map<string, ProjectCompact>;
		selected: SvelteSet<string>;
	} = $props();
</script>

<ul class="divided">
	{#each specimens as specimen (specimen.id)}
		{const { id, project_id } = $derived(specimen)}
		{const project = $derived(projects.get(project_id))}
		<ListRow
			title={specimen.name}
			href={specimenHref(id)}
			subtitle={project?.name}
			subtitleHref={project && resolve('/(app)/projects/[id]', { id: project_id })}
			bind:checked={
				() => selected.has(id), (checked) => (checked ? selected.add(id) : selected.delete(id))
			}
		>
			<div class="muted">
				{specimen.readable_id} · {formatLabel(specimen.type_)} ·
				<i>{formatLabel(specimen.species)}</i> · {specimen.tissue} · Received
				<Time datetime={specimen.received_or_created_at} />
			</div>
		</ListRow>
	{/each}
</ul>
