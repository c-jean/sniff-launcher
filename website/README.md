# sniff website

The landing page of sniff, built with [Astro](https://astro.build) and published at
<https://c-jean.github.io/sniff-launcher/>.

## Development

You need Node 24 and pnpm 11.

```sh
pnpm install
pnpm dev      # http://localhost:4321/sniff-launcher/
pnpm test     # demo order, manual search, background and saved theme
pnpm check    # types
pnpm build    # into dist/
```

## Where things are

| Path | What it holds |
| --- | --- |
| `src/pages` | The landing page and the 404 page |
| `src/components` | One component per part of the page |
| `src/lib` | The demo's repositories and search, the manual and the background |
| `src/styles` | `global.css`: colors, type, frame and dock. `stage.css`: the window of sniff |
| `public` | Favicon, touch icon, sitemap and `theme.js`, which restores the chosen theme |

## Keeping it true to the app

The repositories in the demo are made up, but the rest mirrors sniff:

- If the app's search changes, update `src/lib/search.ts` and `test/search.test.ts`.
- If a command or key changes, update `src/lib/manual.ts`.

## Publishing

`.github/workflows/pages.yml` tests, builds and publishes the site on every push to
`main` that touches `website/`. In the repository settings, under Pages, the source
must be **GitHub Actions**.
