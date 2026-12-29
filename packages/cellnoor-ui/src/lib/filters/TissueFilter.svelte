<script lang="ts">
	import { cellnoorClient, errorMessage } from '../client.ts';
	import { toast } from '../toasts.svelte.ts';
	import MultiSelectFilter from './MultiSelectFilter.svelte';
	import { SpecimenFormFieldName } from './specimen.ts';

	let options = $state<Map<string, string>>();
	let latestTerm = '';

	async function search(input: string) {
		const term = input.trim();
		latestTerm = term;

		if (!term) {
			options = undefined;
			return;
		}

		const result = await cellnoorClient
			.GET('/specimens/tissues', { params: { query: { trgm_similar_to: term } } })
			.catch(() => null);

		if (term !== latestTerm) return;

		if (!result?.data) {
			toast(result?.error ? errorMessage(result.error) : 'Could not reach the server', false);
			return;
		}

		options = new Map(result.data.map((tissue) => [tissue, tissue]));
	}
</script>

<MultiSelectFilter
	name={SpecimenFormFieldName.Tissue}
	label="Tissue"
	options={options ?? new Map()}
	emptyText={options ? undefined : 'Type to search'}
	onsearch={search}
/>
