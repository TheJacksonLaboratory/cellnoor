import { error, redirect } from '@sveltejs/kit';
import { resolve } from '$app/paths';
import { cellnoorClient, unwrap } from '#lib/client.ts';

export async function load({ url }) {
	const ids = url.searchParams.getAll('ids');

	if (!ids.length) {
		redirect(307, resolve('/(app)/chromium-datasets'));
	}

	const datasets = await cellnoorClient
		.POST('/chromium-datasets/search/detailed', {
			body: {
				filter: { id: { in: ids } },
				order_by: { field: 'delivered_at', desc: true },
				limit: null
			}
		})
		.then(unwrap);

	if (!datasets.length) {
		error(404, 'No datasets found');
	}

	return { datasets };
}
