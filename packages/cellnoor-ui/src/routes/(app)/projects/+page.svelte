<script lang="ts">
	import { resolve } from '$app/paths';
	import FilteredList from '#lib/FilteredList.svelte';
	import { cellnoorClient } from '#lib/client.ts';
	import DateRange from '#lib/filters/DateRange.svelte';
	import FilterGroup from '#lib/filters/FilterGroup.svelte';
	import MultiSelectFilter from '#lib/filters/MultiSelectFilter.svelte';
	import PageSize from '#lib/filters/PageSize.svelte';
	import Sort from '#lib/filters/Sort.svelte';
	import TagInput from '#lib/filters/TagInput.svelte';
	import ListRow from '#lib/ListRow.svelte';
	import Members from '#lib/Members.svelte';
	import Time from '#lib/Time.svelte';
	import type { ProjectField } from 'cellnoor-client/cellnoor-types.ts';
	import { FormFieldName } from './field-parsers.ts';

	let { data } = $props();

	const { projectList, projectNames, personNames, orderBy, limit } = $derived(data);

	const sortFields = new Map<ProjectField, string>([
		['started_at', 'Date started'],
		['ended_at', 'Date ended'],
		['name', 'Name']
	]);
</script>

<FilteredList title="Projects" noun={{ singular: 'project' }} {limit} count={projectList.length}>
	{#snippet filters()}
		<FilterGroup label="Results">
			<Sort fields={sortFields} {orderBy} />
			<PageSize {limit} />
		</FilterGroup>
		<FilterGroup label="Project">
			<MultiSelectFilter name={FormFieldName.Id} label="Name" options={projectNames} />
			<MultiSelectFilter name={FormFieldName.CreatedBy} label="Created by" options={personNames} />
			<DateRange from={FormFieldName.ActiveFrom} to={FormFieldName.ActiveTo} label="Active" />
		</FilterGroup>
	{/snippet}

	{#if projectList.length}
		<ul class="divided">
			{#each projectList as project (project.id)}
				<ListRow title={project.name} href={resolve('/(app)/projects/[id]', { id: project.id })} />
			{/each}
		</ul>
	{:else}
		<p>No projects match these filters.</p>
	{/if}
</FilteredList>
