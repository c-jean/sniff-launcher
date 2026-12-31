import assert from 'node:assert/strict';
import { test } from 'node:test';
import { repositories } from '../src/lib/repositories.ts';
import { match, search } from '../src/lib/search.ts';

// What the Rust app lists for these repositories and queries.
const expected: Record<string, string> = {
	p: 'payments-api,payments-api-hotfix,data-pipeline,api-playground,mobile-app',
	pa: 'payments-api,payments-api-hotfix,api-playground',
	pay: 'payments-api,payments-api-hotfix,api-playground',
	a: 'api-playground,advent-of-code,payments-api,mobile-app,payments-api-hotfix,data-pipeline,storefront,design-system,dotfiles',
	ap: 'api-playground,payments-api,mobile-app,payments-api-hotfix,data-pipeline',
	api: 'api-playground,payments-api,payments-api-hotfix,data-pipeline',
	d: 'design-system,data-pipeline,dotfiles,api-playground,advent-of-code,mobile-app,payments-api,payments-api-hotfix',
	de: 'design-system,dotfiles,data-pipeline,advent-of-code,mobile-app',
	do: 'dotfiles,advent-of-code,data-pipeline',
	main: 'storefront,dotfiles,advent-of-code',
	fix: 'payments-api-hotfix,mobile-app',
	m: 'mobile-app,payments-api,design-system,payments-api-hotfix,storefront,dotfiles,advent-of-code',
	s: 'storefront,design-system,payments-api,payments-api-hotfix,dotfiles,api-playground,mobile-app',
	st: 'storefront,design-system,payments-api-hotfix',
	ref: 'storefront,payments-api',
	hot: 'payments-api-hotfix',
	of: 'advent-of-code,payments-api-hotfix,dotfiles,storefront',
	app: 'api-playground,mobile-app,data-pipeline',
	rp: 'api-playground',
	ad: 'advent-of-code,api-playground,payments-api',
};

for (const [query, names] of Object.entries(expected)) {
	test(`orders "${query}" like the app`, () => {
		assert.equal(search(repositories, query).map((found) => found.item.name).join(','), names);
	});
}

test('lists everything, most recent first, without a query', () => {
	assert.deepEqual(search(repositories, '').map((found) => found.item), repositories);
});

test('marks the letters that matched, and nothing when they are missing', () => {
	assert.deepEqual(match('payments-api', 'API')?.positions, [9, 10, 11]);
	assert.equal(match('storefront', 'zzz'), null);
});
