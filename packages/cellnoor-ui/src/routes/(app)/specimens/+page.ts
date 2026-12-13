import { cellnoorClient, unwrap } from '#lib/client.ts';
import type { SpecimenField, SpecimenPredicate } from 'cellnoor-client/cellnoor-types.ts';
import { toLimit, toOrderBy, toPredicates } from '#lib/filters/utils.ts';
import { specimenFilterFieldParsers } from '#lib/filters/specimen.ts';
import { specimenListFilterFieldParsers } from './field-parsers.ts';
import { SvelteSet } from 'svelte/reactivity';

export async function load({ url }) {
	const orderBy = toOrderBy<SpecimenField>(url.searchParams, 'received_or_created_at');
	const limit = toLimit(url.searchParams);

	const specimens = await cellnoorClient
		.POST('/specimens/search', {
			body: {
				filter: {
					all_of: [
						...toPredicates<SpecimenPredicate>(specimenListFilterFieldParsers, url.searchParams),
						...toPredicates(specimenFilterFieldParsers, url.searchParams).map((p) => p.specimen)
					]
				},
				order_by: orderBy,
				limit
			}
		})
		.then(unwrap);

	return { specimens, selected: new SvelteSet<string>(), orderBy, limit };
}
