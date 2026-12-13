<script lang="ts">
	import { resolve } from '$app/paths';
	import ChromiumDatasetList from '#lib/ChromiumDatasetList.svelte';
	import { cellnoorClient, mutate } from '#lib/client.ts';
	import DetailsPage from '#lib/details/DetailsPage.svelte';
	import { formatDate } from '#lib/format.ts';
	import MultiSelect from '#lib/MultiSelect.svelte';
	import SelectionToolbar from '#lib/SelectionToolbar.svelte';
	import SpecimenList from '#lib/SpecimenList.svelte';
	import DataTable from '#lib/table/DataTable.svelte';
	import SharedFacts from '#lib/table/SharedFacts.svelte';
	import type { Column, Fact } from '#lib/table/columns.ts';
	import ViewDetails from '#lib/ViewDetails.svelte';
	import type { Person } from 'cellnoor-client/cellnoor-types.ts';

	let { data } = $props();

	const { project, specimens, datasets, selectedSpecimens, selectedDatasets, projects, people } =
		$derived(data);

	const params = $derived({ path: { id: project.id } });

	const facts = $derived(
		[
			{ label: 'Created by', value: people.get(project.created_by)?.name },
			{ label: 'Started', value: formatDate(project.active_period.started_at) },
			{
				label: 'Ended',
				value: project.active_period.ended_at && formatDate(project.active_period.ended_at)
			}
		].filter((f): f is Fact => !!f.value)
	);

	const members = $derived(project.members.flatMap((id) => people.get(id) ?? []));

	const nonMembers = $derived(
		new Map(
			people
				.values()
				.filter((p) => !project.members.includes(p.id))
				.map((p) => [p.id, p.name])
		)
	);

	const memberColumns: Column<Person>[] = [
		{ label: 'Name', text: (p) => p.name },
		{ label: 'Email', text: (p) => p.email },
		{ label: 'ORCID', text: (p) => p.orcid }
	];

	let toAdd = $state<string[]>([]);

	async function addMembers(e: SubmitEvent) {
		e.preventDefault();

		if (
			await mutate(cellnoorClient.POST('/projects/{id}/people', { params, body: toAdd }), 'Added')
		) {
			toAdd = [];
		}
	}

	const tabs = $derived([
		{ value: 'project', label: 'Project' },
		{ value: 'specimens', label: 'Specimens', count: specimens.length },
		{ value: 'chromium-datasets', label: 'Chromium datasets', count: datasets.length }
	]);
</script>

{#snippet removeMember(person: Person)}
	<button
		class="button"
		aria-label="Remove {person.name}"
		onclick={() =>
			mutate(
				cellnoorClient.DELETE('/projects/{id}/people', { params, body: [person.id] }),
				'Removed'
			)}
	>
		Remove
	</button>
{/snippet}

<DetailsPage title={project.name} label="Project contents" {tabs}>
	{#snippet children(tab)}
		{#if tab === 'project'}
			<SharedFacts {facts} />
			<form class="cluster add-members" onsubmit={addMembers}>
				<MultiSelect label="Add members" options={nonMembers} bind:value={toAdd} />
				<button class="button" disabled={!toAdd.length}>Add</button>
			</form>
			<DataTable label="Members" rows={members} columns={memberColumns} actions={removeMember} />
		{:else if tab === 'specimens'}
			{#if specimens.length}
				<div class="cluster">
					<SelectionToolbar selected={selectedSpecimens} ids={specimens.map((s) => s.id)} />
					<ViewDetails selected={selectedSpecimens} action={resolve('/(app)/specimens/details')} />
				</div>
				<SpecimenList {specimens} {projects} selected={selectedSpecimens} />
			{:else}
				<p>This project has no specimens.</p>
			{/if}
		{:else if datasets.length}
			<div class="cluster">
				<SelectionToolbar selected={selectedDatasets} ids={datasets.map((ds) => ds.id)} />
				<ViewDetails
					selected={selectedDatasets}
					action={resolve('/(app)/chromium-datasets/details')}
				/>
			</div>
			<ChromiumDatasetList {datasets} {projects} selected={selectedDatasets} />
		{:else}
			<p>This project has no Chromium datasets.</p>
		{/if}
	{/snippet}
</DetailsPage>

<style>
	.add-members {
		align-items: end;
	}
</style>
