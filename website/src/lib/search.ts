// The search of the demo. It scores like the matcher sniff uses (nucleo), so the
// list comes out in the same order as in the terminal. See test/search.test.ts.

export interface Match {
	score: number;
	/** Positions of the matching characters. */
	positions: number[];
}

const MATCH = 16;
const GAP_START = 3;
const GAP_EXTENSION = 1;
const CONSECUTIVE = GAP_START + GAP_EXTENSION;

/** A match at the start of a word is worth more. */
function boundary(text: string, at: number): number {
	if (at === 0) return 10;
	if (text[at - 1] === '/') return 9;
	return /[^a-z0-9]/i.test(text[at - 1]) ? 8 : 0;
}

/** The best way to find the letters of `query`, in order, within `text`. */
export function match(text: string, query: string): Match | null {
	const haystack = text.toLowerCase();
	const needle = query.toLowerCase();
	const memo = new Map<string, Match | null>();

	// The best match of needle[i..] with needle[i] at `at`, inside a run that started with `run`.
	function from(i: number, at: number, run: number): Match | null {
		const key = `${i},${at},${run}`;
		const known = memo.get(key);
		if (known !== undefined) return known;
		const bonus = Math.max(boundary(haystack, at), run);
		const own = MATCH + (i === 0 ? bonus * 2 : bonus);
		let best: Match | null = i === needle.length - 1 ? { score: own, positions: [at] } : null;
		for (let next = at + 1; i < needle.length - 1 && next < haystack.length; next++) {
			if (haystack[next] !== needle[i + 1]) continue;
			const gap = next - at - 1;
			const carried = gap === 0 ? Math.max(run, boundary(haystack, at), CONSECUTIVE) : 0;
			const rest = from(i + 1, next, carried);
			if (!rest) continue;
			const score = own + rest.score - (gap ? GAP_START + (gap - 1) * GAP_EXTENSION : 0);
			if (!best || score > best.score) best = { score, positions: [at, ...rest.positions] };
		}
		memo.set(key, best);
		return best;
	}

	if (!needle) return { score: 0, positions: [] };
	let best: Match | null = null;
	for (let at = 0; at < haystack.length; at++) {
		if (haystack[at] !== needle[0]) continue;
		const found = from(0, at, 0);
		if (found && (!best || found.score > best.score)) best = found;
	}
	return best;
}

export interface Found<T> {
	item: T;
	in: 'name' | 'branch';
	positions: number[];
}

/** Names before branches, best score first, and otherwise the order given. */
export function search<T extends { name: string; branch: string }>(items: T[], query: string): Found<T>[] {
	const found: (Found<T> & { score: number })[] = [];
	for (const item of items) {
		const byName = match(item.name, query);
		const hit = byName ?? match(item.branch, query);
		if (hit) found.push({ item, in: byName ? 'name' : 'branch', positions: hit.positions, score: hit.score });
	}
	// Sorting is stable, so equal scores keep the most recent first.
	return found.sort((a, b) => Number(b.in === 'name') - Number(a.in === 'name') || b.score - a.score);
}
