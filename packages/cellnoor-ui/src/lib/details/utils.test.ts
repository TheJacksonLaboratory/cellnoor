import { expect, test } from 'bun:test';
import { hrefWith } from './utils.ts';

test('hrefWith sets a parameter and keeps the others', () => {
	const url = new URL('https://x.test/libraries/details/?ids=a');

	expect(hrefWith(url, 'tab', 'specimens', 'libraries')).toBe(
		'/libraries/details/?ids=a&tab=specimens'
	);
});

test('hrefWith still points at the page when removing the default leaves no parameters', () => {
	const url = new URL('https://x.test/projects/1/?tab=specimens');

	expect(hrefWith(url, 'tab', 'project', 'project')).toBe('/projects/1/');
});
