import { cellnoorClient, unwrap } from '#lib/client.ts';

export const searchLibraries = (ids: string[]) =>
	cellnoorClient
		.POST('/libraries/search/detailed', {
			body: {
				filter: { id: { in: ids } },
				order_by: { field: 'prepared_at', desc: true },
				limit: null
			}
		})
		.then(unwrap);

// Not the generated `LibraryDetailed`: openapi-fetch turns tuples (e.g. `sizing_range`) into arrays
export type LibraryDetailed = Awaited<ReturnType<typeof searchLibraries>>[number];
