import { error, redirect } from '@sveltejs/kit';
import { resolve } from '$app/paths';
import { cellnoorClient, unwrap } from '#lib/client.ts';

export async function load({ url }) {
	const ids = url.searchParams.getAll('ids');

	if (!ids.length) {
		redirect(307, resolve('/(app)/specimens'));
	}

	const specimens = await cellnoorClient
		.POST('/specimens/search/detailed', {
			body: {
				filter: { id: { in: ids } },
				order_by: { field: 'received_or_created_at', desc: true },
				limit: null
			}
		})
		.then(unwrap);

	if (!specimens.length) {
		error(404, 'No specimens found');
	}

	return { specimens };
}
