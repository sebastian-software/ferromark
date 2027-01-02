# Contributing to ferromark v3

Clone `sebastian-software/ferromark` and check out `main`. The v3 line builds on
the original Ferromark history and the separately developed v2 core. Read
[the integration decision](docs/arch/ADR-0015-v2-repository-integration.md) and
[upstream provenance](UPSTREAM.md) before changing the architecture.

The MSRV is derived from `workspace.package.rust-version` in `Cargo.toml`.
`rust-toolchain.toml` selects that toolchain with Clippy and rustfmt. CI tests
both the MSRV and stable on Linux, macOS, and Windows.

## Required local checks

```sh
cargo test --locked --all-features
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo fmt --all --check
cargo bench --workspace --no-run --locked
```

Changes to workspace structure, Node packaging, or release tooling also require
the repository contracts and real Rust package rehearsal:

```sh
pnpm --dir scripts install --frozen-lockfile
pnpm --dir scripts test
python3 -m unittest discover -s scripts -p 'test_*.py'
python3 scripts/rehearse-rust-packages.py /tmp/ferromark-rust-packages-check
```

Use a new output directory for each rehearsal. These checks complement the
library and Node tests; they verify release versioning, workspace contracts,
archive contents, and an isolated consumer. Custom plugin distributions also
require the [bundle installation checks](docs/plugin-bundles.md).

`ferromark` is the workspace root package: its `src/`, `tests/`, `benches/`
and `examples/` sit at the top level. The workspace members are `node/native`
(private Node.js bindings), `transforms` (optional Rust AST passes), and
`node/plugin-fixture` (an unpublished native plugin test crate). Optional
engines are features of the root package: `ferriki` for highlighting and
`ferrigura` for Mermaid diagrams. Workspace
checks cover the root package and all members. A Cargo `include` list decides
what the published archive contains, so compare `cargo package --list` whenever
you change it.

When you push to a pull request, the `CI` and `Native plugin bundles` workflows cancel
their run of the previous commit. Another run never cancels their runs on `main`,
manual runs, or re-runs.

Releases are automatic. Every push to `main` updates one release pull request,
and **merging that pull request tags the version and publishes both
registries**, so a change that lands on `main` is a change you are willing to
ship. See [releasing](docs/releasing.md) and
[ADR-0020](docs/arch/ADR-0020-standards-release-blueprint.md).

Ferriki dependency changes also require both [current release checks](scripts/ferriki-current/README.md).
They exercise the current Cargo archive and Node addon against pinned published
Ferriki crates, npm peer, and assets while retaining the original 1.1.2 expected
output. Do not regenerate historical snapshots to make a dependency bump pass.

The [shared native npm tooling](docs/native-npm-tooling.md) owns the common build,
loader, platform generation, and package checks.

Node and release changes also require the [package checks](docs/releasing.md#local-package-checks).
Those checks build a plain addon; reproducing the published, profile-guided one
needs the `llvm-tools` rustup component and `FERROMARK_PGO=1`, as described in
[ADR-0019](docs/arch/ADR-0019-profile-guided-native-addon.md).
Website changes require `pnpm install --frozen-lockfile`, `pnpm format:check`,
`pnpm lint`, `pnpm typecheck`, `pnpm run audit`, and `pnpm build` from
`homepage/`. The build checks all prerendered routes, navigation, and documentation content.

The Node and homepage workspaces own their Oxfmt configuration. Run
`pnpm format` in the affected workspace before checking formatting. Their
ESLint, Oxlint, and spelling configurations carry project-specific adjustments.
Keep generated-file exclusions in `.prettierignore`. The homepage's frozen benchmark guide
and benchmark figures are excluded through
`.prettierignore`; build output and generated route types are also excluded from
linting. The build still checks the generated navigation and benchmark content,
including the measured figures the landing page states.

The Node workspace keeps TypeScript 7 for `tsc` through the `@typescript/native`
alias. The `typescript` alias supplies the TypeScript 6 API required by
`typescript-eslint`, following the [upstream compatibility guidance](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/#running-side-by-side-with-typescript-6-0).
Both Oxlint and ESLint run in the Node and homepage lint gates.

The NAPI-generated `node/ferromark/native.d.ts` is also excluded from formatting
and linting; native builds regenerate it and TypeScript checks the package types.

## Repository contracts

```sh
(cd scripts && pnpm install --frozen-lockfile && pnpm format:check)
node --test scripts/test-*.mjs
python3 -m unittest discover -s scripts -p 'test_*.py'
```

All `uses:` entries must be full commit SHAs with the version in a trailing
comment. The CI `fmt` job enforces that with the organization's shared
[`check-action-pins`](https://github.com/sebastian-software/project-infra/tree/v0.3.0/.github/actions)
action rather than a repository-local copy. Use US English and Conventional
Commits; breaking changes use `!` or a `BREAKING CHANGE:` footer.

## Documentation changes

Start with the reader's task and verify API claims against the public types,
implementation, and existing tests. Update the guide that owns the contract,
link to it from the relevant README and website entry point, and retain
architectural rationale in `docs/arch/`. For JSX, the [Node guide](docs/jsx-node.md)
owns Node workflows and the [renderer contract](docs/jsx-renderer.md) owns core output.
Avoid duplicating full option lists that the typed reference already owns.

Make examples complete: include imports, source, compiler setup, and observable
results. Execute changed examples against the local build; test offline claims
with downloads disabled. Distinguish source on `main` from published versions
and preserve the API's trust, ownership, and error contracts. Run the affected
workspace's formatting and documentation checks; website content also needs
the website checks above. Edit generated README content through its source as
described below.

## The Ferramenta family block

Edit `README.md.src`, then run `mise run readme:write` and `mise run readme:check`.
The CLI and theme revisions are pinned in `mise.toml`, `mise.lock`, and
`mdtheme.yaml`. See [README themes](docs/readme-theme.md).
The npm README's compact family block is generated separately:

```sh
node ./scripts/check-readme-family.mjs --write
node ./scripts/check-readme-family.mjs
```

## Benchmarks and conformance

For a complete manual comparison and homepage update, use the
[benchmark runbook](benchmarks/manual-comparison/README.md). A repo-local
[agent skill](.agents/skills/manual-benchmarks/SKILL.md) follows the same commands.

Preserve archived measurements and specification fixtures byte for byte.
Do not edit benchmark numbers by hand. Each directory under `benchmarks/`
documents its own measured workload, build settings, and source preparation.
The imported reports retain their original paths and commit references.
The old v1 Criterion comparison gate cannot compare the new suite names;
CI validates all v2 benchmark builds and Python harness tests instead.

## Coverage and dependency policy

CI retains the 90% Rust line coverage gate. It excludes the N-API library,
which is exercised by the Node tests. Run `cargo llvm-cov --workspace --exclude
ferromark-node --all-features --locked --fail-under-lines 90 -- --test-threads=1` for the same gate.

CI uploads the generated `lcov.info` as the `rust-coverage` artifact for 30 days
and links it from the coverage job summary. The upload runs before the coverage
floor check, so the report remains available when coverage falls below 90%; the
summary link is omitted when report generation or upload does not produce an
artifact.

`cargo deny check` and RustSec retain the repository's dependency checks.

Coverage work must improve checked behavior, with a documented reason for any
exclusion. See the [coverage audit](docs/reports/2026-09-15-coverage/README.md)
for measured scope and remaining gaps, and the
[test-quality decision](docs/decisions/2026-09-15-test-quality.md) for oracle and
coverage acceptance rules.
