import type { ResolvedPathname } from '$app/types';

export type Column<T> = {
	group?: string;
	label: string;
	shortLabel?: string;
	text: (row: T) => string | null | undefined;
	href?: (row: T) => ResolvedPathname;
	numeric?: boolean;
	wrap?: boolean;
	italic?: boolean;
};

export type Fact = { group?: string; label: string; value: string; italic?: boolean };

export function partition<T>(rows: T[], columns: Column<T>[]) {
	const shared: Fact[] = [];
	const varying: Column<T>[] = [];

	for (const column of columns) {
		const texts = rows.map((row) => column.text(row) || null);
		const [first] = texts;

		if (texts.every((t) => t === null)) {
			continue;
		}

		if (first !== null && texts.every((t) => t === first)) {
			const { group, label, shortLabel, italic } = column;
			shared.push({ group, label: shortLabel ?? label, value: first, italic });
		} else {
			varying.push(column);
		}
	}

	return { shared, varying };
}
