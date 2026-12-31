import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { runInNewContext } from 'node:vm';

const script = readFileSync(new URL('../public/theme.js', import.meta.url), 'utf8');

/** The coat the page ends up wearing when `saved` is what the browser remembers. */
function worn(saved: () => string | null): string | undefined {
	const dataset: { coat?: string } = {};
	runInNewContext(script, { localStorage: { getItem: saved }, document: { documentElement: { dataset } } });
	return dataset.coat;
}

test('the chosen coat is put back on the page', () => {
	for (const coat of ['midnight', 'moss', 'daylight']) assert.equal(worn(() => coat), coat);
});

test('with nothing saved, or something unknown, the page keeps the default coat', () => {
	assert.equal(worn(() => null), undefined);
	assert.equal(worn(() => 'neon'), undefined);
});

test('blocked storage does not break the page', () => {
	assert.equal(worn(() => { throw new Error('denied'); }), undefined);
});
