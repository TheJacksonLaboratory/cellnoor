import { expect, mock, test } from 'bun:test';
import type { DbError, JsonRejection, PersonError } from 'cellnoor-client/cellnoor-types.ts';

mock.module('$app/navigation', () => ({ invalidate: async () => {} }));
mock.module('./toasts.svelte.ts', () => ({ toast: () => {} }));

const { errorMessage } = await import('./client.ts');

test('errorMessage shows the message of a rejected request body', () => {
	expect(errorMessage({ status: 422, message: 'missing field `name`' } as JsonRejection)).toBe(
		'missing field `name`'
	);
});

test('errorMessage explains each kind of error', () => {
	const message = (error: object) => errorMessage(error as DbError | PersonError);

	expect(message({ type: 'resource_not_found' })).toBe(
		"Item not found (or you don't have access to it)"
	);
	expect(
		message({
			type: 'invalid_reference',
			referencing_field: 'project_id',
			referencing_resource: 'specimen'
		})
	).toBe('Invalid project id for specimen');
	expect(message({ type: 'expired_api_key', expired_at: '2026-12-09T12:00:00Z' })).toBe(
		'API key expired on 2026-12-09'
	);
	expect(message({ type: 'invalid_email', email: 'nope' })).toBe(
		'nope is not a valid email address'
	);
	expect(message({ type: 'no_auth_found' })).toBe('You are not signed in');
});
