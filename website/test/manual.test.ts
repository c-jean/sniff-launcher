import assert from 'node:assert/strict';
import { test } from 'node:test';
import { lookup, manual } from '../src/lib/manual.ts';

test('an empty search shows the whole manual', () => {
	assert.equal(lookup(manual, '  ').length, manual.length);
});

test('every word has to appear, in any case', () => {
	assert.deepEqual(lookup(manual, 'THEME moss').map((hit) => hit.title), ['sniff theme <name>']);
	assert.ok(lookup(manual, 'windows').some((hit) => hit.group === 'Questions'));
});

test('a group narrows the search', () => {
	assert.ok(lookup(manual, '', 'Keys').every((hit) => hit.group === 'Keys'));
	assert.deepEqual(lookup(manual, 'theme', 'Keys'), []);
});

test('every command has an example that runs as it is', () => {
	for (const { example } of lookup(manual, '', 'Commands')) assert.match(example!, /^sniff[^<>|]*$/);
});

test('nothing found is an empty list', () => {
	assert.deepEqual(lookup(manual, 'zzz'), []);
});
