import { cellnoorClient, unwrap } from '#lib/client.ts';
import type { LibraryField, LibraryPredicate } from 'cellnoor-client/cellnoor-types.ts';
import { toLimit, toOrderBy, toPredicates } from '#lib/filters/utils.ts';
import { libraryFilterFieldParsers } from './field-parsers.ts';
import { SvelteSet } from 'svelte/reactivity';

export async function load({ url }) {
	const orderBy = toOrderBy<LibraryField>(url.searchParams, 'prepared_at');
	const limit = toLimit(url.searchParams);

	const libraries = await cellnoorClient
		.POST('/libraries/search/ui', {
			body: {
				filter: {
					all_of: toPredicates<LibraryPredicate>(libraryFilterFieldParsers, url.searchParams)
				},
				order_by: orderBy,
				limit
			}
		})
		.then(unwrap);

	return { libraries, selected: new SvelteSet<string>(), orderBy, limit };
}
