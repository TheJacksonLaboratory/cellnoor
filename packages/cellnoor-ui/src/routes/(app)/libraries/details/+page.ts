import { error, redirect } from '@sveltejs/kit';
import { resolve } from '$app/paths';
import { searchLibraries } from '#lib/details/library.ts';

export async function load({ url }) {
	const ids = url.searchParams.getAll('ids');

	if (!ids.length) {
		redirect(307, resolve('/(app)/libraries'));
	}

	const libraries = await searchLibraries(ids);

	if (!libraries.length) {
		error(404, 'No libraries found');
	}

	return { libraries };
}
