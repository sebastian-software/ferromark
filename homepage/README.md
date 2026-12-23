# Ferromark homepage

This private workspace contains the Ardo 6 site for Ferromark.
See [CONTRIBUTING.md](../CONTRIBUTING.md) for repository checks and the boundaries
between the native engine, Node.js bindings, and website.

## Monografie homepage and guides

The site consumes `ferramenta-family` from the exact Git revision in
`package.json`. Keep the `&path:/packages/family` suffix and update the
lockfile with pnpm when changing the revision. The family repository
ships its TypeScript and Vanilla Extract source, which Ardo compiles with the site,
so no registry release or build output is needed. The SSR tests under `scripts/`
run Vite without Ardo and therefore load `@vanilla-extract/vite-plugin` themselves.

The homepage follows Ferramenta ADR-0013. `MonoProductPage` supplies the
opening, guide and installation controls. `MonoChapter` and `MonoSpread`
lay out the story. The shared [product example](https://ferramenta.dev/kit/product/)
and [component gallery](https://ferramenta.dev/kit/components/) show the
available patterns. Keep new reusable behavior in Ferramenta.

The homepage uses the Foundry Edition theme (`homeTheme="foundry"` in
`app/root.tsx`); the guides keep the light Monografie theme.

`app/root.tsx` passes `MonoHeader` through Ardo's header slot on every page and
renders `MonoFooter` outside Ardo's main landmark. On the guides the header also
carries Ardo's mobile documentation menu and search; `MonoReadingLayout`
combines the section navigation, the bounded reading surface and Ardo's live
outline. The build fails when a page renders a class of the Ferra theme or the
original kit, or when a source imports their stylesheets. The release tag in the header and the toolchain minimums come from the
build-time snapshot in `app/data/release.json`.

Ferromark's own specimens live in `app/components/`: the rendered sheets with
line linking (`rendered-sheets.tsx`), the engine drawing, the workbench panels
(`feature-sections.tsx`), the overview, specification layers and benchmark tables (`ecosystem-sections.tsx`), the chart
data mapping (`homepage-evidence.tsx`) and the card contents. The shared race
chart, layer stack, workbench, modal, coverage table and finale live in Ferramenta.
Their one stylesheet, `homepage-specimens.css`, uses the package's `--mono-*`
tokens, and the build fails on any selector there that is not scoped to an
`fm-` class. Shared patterns belong in the family package and its kit.

`app/components/document-heading.tsx` preserves published Ardo 4 heading URLs
as aliases of Ardo 6's slugs. This keeps compatibility markup out of the
generated benchmark guide, which remains owned by its publisher.

`MonoBenchmarkTable` supplies the captioned, keyboard-scrollable table and
shared measurement styles. `app/components/benchmark-comparison.tsx` retains
all platform grouping, source links, missing-value handling, conformance
qualifiers, and calculation rules. The seven benchmark fixture tests cover
those rules independently of presentation.

The build snapshots the canonical release version from
`../node/ferromark/package.json` (and the minimum Rust and Node.js versions from
`../Cargo.toml` and that manifest) into `app/data/release.json` before dev,
typecheck, and build. Browser code imports that snapshot rather than reaching
outside Ardo's project boundary. The build verifier checks the rendered
version against the canonical manifest.

## Homepage data

Samples imported from `homepage-samples.json` are real output of the published packages.
`pnpm samples` (`scripts/render-homepage-samples.mjs`) installs the released
`ferromark` (the version in `node/ferromark/package.json`) and the pinned
`@ferriki/core` and `@ferrigura/core` into a temporary directory, renders each
sample and writes `app/data/homepage-samples.json` with the versions in
`renderedWith`. Never edit that file by hand; run the script again after a
release. A release candidate can retain samples from an earlier published
version: their captions and per-engine labels must match `renderedWith`, while
the product badge must match the release manifest. The build rejects missing
or malformed package versions and mismatched attributions. These
checks validate the recorded metadata and displayed labels; the generator's
published-package execution establishes the sample output. Regenerate only
after the target version is available on npm.

The FFM, GitHub reference, emoji, abbreviation and MDX panels in the workbench
are hand-written. When their text changes, or after a release, compare each one
with the published package using the options the panel displays.

The chart, its table and the agreement table read the repository's own
benchmark and conformance data (`benchmark-platform-values.json`,
`benchmark-projects.json`, `comparison-conformance.json`) through
`app/components/homepage-data.ts`, which fails the build when a new campaign no
longer supports a claim the copy makes.

## Development and checks

Run these commands from `homepage/`:

```sh
pnpm install --frozen-lockfile
pnpm dev
```

Before shipping website changes, run:

```sh
pnpm format:check
pnpm lint
pnpm typecheck
pnpm run audit
pnpm build
```

Use `pnpm format` when formatting is needed. The build prerenders the site,
verifies routes, published section anchors, search records, navigation, and
benchmark content, and runs the benchmark platform tests. Preserve generated benchmark data and upstream attribution;
follow the repository's benchmark workflow when measured content needs updating.
