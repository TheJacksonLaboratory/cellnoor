export function hrefWith(
	url: Pick<URL, 'href'>,
	name: string,
	value: string,
	defaultValue?: string
) {
	const next = new URL(url.href);

	if (value === defaultValue) {
		next.searchParams.delete(name);
	} else {
		next.searchParams.set(name, value);
	}

	return next.pathname + next.search;
}

export const sharedCaption = (n: number, noun: string) =>
	n > 1 ? `Shared among all ${n} ${noun}` : undefined;
