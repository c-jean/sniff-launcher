import assert from 'node:assert/strict';
import { test } from 'node:test';
import { glyph, intensity, RIPPLE_LIFE, TRAIL_LIFE } from '../src/lib/field.ts';

const quiet = { trail: [], ripples: [] };

test('the drifting scent stays between nothing and full', () => {
	for (let x = 0; x < 2000; x += 137) for (let y = 0; y < 1200; y += 91) {
		const value = intensity(x, y, x / 100, quiet);
		assert.ok(value >= 0 && value <= 1);
	}
});

test('the pointer leaves a trail that fades away', () => {
	const at = (age: number) => intensity(300, 300, 0, { trail: [{ x: 300, y: 300, age }], ripples: [] });
	assert.equal(at(0), 1);
	assert.ok(at(TRAIL_LIFE / 2) < at(0));
	assert.equal(at(TRAIL_LIFE), intensity(300, 300, 0, quiet));
});

test('a click sends a ring that travels outwards', () => {
	const ripples = [{ x: 0, y: 0, age: RIPPLE_LIFE / 4 }];
	const radius = 420 * (RIPPLE_LIFE / 4);
	assert.ok(intensity(radius, 0, 0, { trail: [], ripples }) > intensity(radius, 0, 0, quiet));
});

test('stronger scent is drawn with a heavier sign, and faint scent is not drawn', () => {
	assert.deepEqual([0, 0.1, 0.4, 0.6, 1].map(glyph), ['', '·', '∙', '~', '≈']);
});
