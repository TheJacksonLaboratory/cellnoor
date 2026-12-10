import { describe, expect, test } from 'bun:test';
import { endOfDay, onOrAfter, onOrBefore, toLimit, toOrderBy, toPredicates } from './utils.ts';

// Day boundaries are local, so the expected UTC times assume this zone (UTC-5 in January)
process.env.TZ = 'America/New_York';

test('toPredicates runs every parser on its values and flattens the results', () => {
	const params = new URLSearchParams('tag=a&tag=b&from=2026-01-02');

	const predicates = toPredicates<object>(
		{
			tag: (values) => ({ tag: values }),
			from: (values) => values.map((date) => ({ date })),
			missing: (values) => values.map((value) => ({ value }))
		},
		params
	);

	expect(predicates).toEqual([{ tag: ['a', 'b'] }, { date: '2026-01-02' }]);
});

test('date bounds cover the whole local day and ignore empty inputs', () => {
	expect(onOrAfter(['2026-01-02', ''])).toEqual([{ gte: '2026-01-02T05:00:00.000Z' }]);
	expect(onOrBefore(['', '2026-01-02'])).toEqual([{ lte: '2026-01-03T04:59:59.999Z' }]);
	expect(endOfDay('2026-01-02')).toBe('2026-01-03T04:59:59.999Z');
});

describe('toOrderBy', () => {
	test('falls back to the defaults', () => {
		expect(toOrderBy(new URLSearchParams(), 'name')).toEqual({ field: 'name', desc: true });
		expect(toOrderBy(new URLSearchParams(), 'name', false)).toEqual({ field: 'name', desc: false });
	});

	test('reads the field and treats any desc other than "false" as descending', () => {
		expect(toOrderBy<string>(new URLSearchParams('sort=created_at&desc=false'), 'name')).toEqual({
			field: 'created_at',
			desc: false
		});
		expect(toOrderBy(new URLSearchParams('desc=1'), 'name', false).desc).toBe(true);
	});
});

test('toLimit defaults to 50 and reads "all" as no limit', () => {
	expect(toLimit(new URLSearchParams())).toBe(50);
	expect(toLimit(new URLSearchParams('limit=100'))).toBe(100);
	expect(toLimit(new URLSearchParams('limit=all'))).toBeNull();
});
