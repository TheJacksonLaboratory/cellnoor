<script lang="ts">
	import DetailsPage from '#lib/details/DetailsPage.svelte';
	import DetailsTab from '#lib/details/DetailsTab.svelte';
	import {
		libraryAttributes,
		libraryName,
		libraryProject,
		libraryType,
		measurementViews,
		preparedBy,
		specimenAttributes,
		specimenName,
		uniqueSpecimens
	} from '#lib/details/columns.ts';

	let { data } = $props();

	const { libraries, projects, people } = $derived(data);

	const title = $derived(
		libraries.length > 1 ? `${libraries.length} libraries` : libraries[0].readable_id
	);

	const specimens = $derived(uniqueSpecimens(libraries));

	const tabs = $derived([
		{ value: 'libraries', label: 'Libraries', count: libraries.length },
		{ value: 'specimens', label: 'Specimens', count: specimens.length }
	]);
</script>

<DetailsPage {title} label="Library contents" {tabs}>
	{#snippet children(tab)}
		{#if tab === 'libraries'}
			<!-- We pass project and prepared_by first because they go in the `Metadata` group, and we want that to appear first -->
			<DetailsTab
				noun="libraries"
				label="Libraries"
				viewLabel="Library view"
				rows={libraries}
				name={libraryName}
				attributes={[
					libraryProject(projects),
					preparedBy(people),
					...libraryAttributes,
					libraryType
				]}
				views={measurementViews(libraries, people)}
			/>
		{:else}
			<DetailsTab
				noun="specimens"
				label="Specimen details"
				viewLabel="Specimen view"
				rows={specimens}
				name={specimenName}
				attributes={specimenAttributes(projects, people)}
			/>
		{/if}
	{/snippet}
</DetailsPage>
