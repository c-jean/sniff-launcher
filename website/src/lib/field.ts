// The scent behind the page: how strong it is at a point, and the sign that shows it.

export interface Mark {
	x: number;
	y: number;
	/** Seconds since it was left. */
	age: number;
}

export const TRAIL_LIFE = 1.6;
export const RIPPLE_LIFE = 1.4;
const TRAIL_REACH = 120;
const RIPPLE_SPEED = 420;
const RIPPLE_WIDTH = 40;

/** From 0 to 1: slow slanted plumes, plus what the pointer and the clicks leave. */
export function intensity(x: number, y: number, time: number, { trail, ripples }: { trail: Mark[]; ripples: Mark[] }): number {
	const wave = Math.sin(x * 0.011 + y * 0.008 + Math.sin(y * 0.006 - time * 0.5) * 2 - time * 0.35);
	let value = Math.max(0, wave) ** 6 * 0.55;

	let near = 0;
	for (const mark of trail) {
		const glow = (1 - Math.hypot(x - mark.x, y - mark.y) / TRAIL_REACH) * (1 - mark.age / TRAIL_LIFE);
		if (glow > near) near = glow;
	}
	value += near;

	for (const mark of ripples) {
		const off = Math.abs(Math.hypot(x - mark.x, y - mark.y) - mark.age * RIPPLE_SPEED);
		if (off < RIPPLE_WIDTH && mark.age < RIPPLE_LIFE) value += (1 - off / RIPPLE_WIDTH) * (1 - mark.age / RIPPLE_LIFE);
	}
	return Math.min(1, value);
}

export function glyph(value: number): string {
	if (value < 0.07) return '';
	if (value < 0.25) return '·';
	if (value < 0.5) return '∙';
	if (value < 0.75) return '~';
	return '≈';
}
