// @ts-check
import { defineConfig } from 'astro/config';

// Published on GitHub Pages, under the name of the repository.
export default defineConfig({
	site: 'https://c-jean.github.io',
	base: '/sniff-launcher',
	vite: { build: { assetsInlineLimit: 0 } },
});
