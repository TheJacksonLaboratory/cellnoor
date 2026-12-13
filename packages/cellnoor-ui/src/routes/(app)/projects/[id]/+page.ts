import { cellnoorClient, MUTABLE_DATA, unwrap } from '#lib/client.ts';
import { SvelteSet } from 'svelte/reactivity';

export const prerender = false;

export async function load({ params, depends }) {
	depends(MUTABLE_DATA);

	const [project, specimens, datasets] = await Promise.all([
		cellnoorClient.GET('/projects/{id}', { params: { path: { id: params.id } } }).then(unwrap),
		cellnoorClient
			.POST('/specimens/search', {
				body: {
					filter: { project_id: params.id },
					order_by: { field: 'received_or_created_at', desc: true },
					limit: null
				}
			})
			.then(unwrap),
		cellnoorClient
			.POST('/chromium-datasets/search/ui', {
				body: {
					filter: { specimen: { project_id: params.id } },
					order_by: { field: 'delivered_at', desc: true },
					limit: null
				}
			})
			.then(unwrap)
	]);

	return {
		project,
		specimens,
		datasets,
		selectedSpecimens: new SvelteSet<string>(),
		selectedDatasets: new SvelteSet<string>()
	};
}
