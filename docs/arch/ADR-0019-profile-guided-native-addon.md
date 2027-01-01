# ADR-0019: Build the published native addons with profile-guided optimization

- Status: Accepted
- Date: 2026-09-16
- Last updated: 2027-01-01

## Context

The [third Apple Silicon round](../reports/2026-09-16-arm-round-3/README.md)
measured profile-guided optimization as a build experiment rather than a code
change. Trained on 29 broad documents plus 45 authored diagnostics and measured
on the other 28 broad documents, which the training never saw, it reported
**1.204× fresh, 1.240× reuse, 1.255× parse and 1.176× render** — more than the
three code rounds delivered together. The same section records that training on
synthetic diagnostics alone leaves render losses on reference pages, so the
training set has to contain real documents of every category.

The report also names the obstacle: at the time, the native matrix produced
eight targets, several of them cross-compiled, and a profile only exists once an
instrumented binary has run. The crates.io crate is a different case entirely: consumers
compile `ferromark` themselves, so no build we control produces their binary.

## Decision

Build the seven native Node addons supported by the current facade. Six builds
set `FERROMARK_PGO=1`, subject to the coverage limits below. The `native` job of
`.github/workflows/ci.yml` builds all seven on every pull request, and the
`build-native` job of `.github/workflows/publish.yml` builds the same set from the
release tag; no addon crosses from one workflow to the other. Leave the
`ferromark` source crate and local development builds unchanged.

Add `node/native/src/bin/pgo_train.rs`, a training driver in the private
`ferromark-node` crate behind a `pgo-train` feature so `napi build` does not
compile it. It depends only on `ferromark` and the standard library — a `cdylib`
cannot be used as a library target, and the addon's N-API surface is a thin
wrapper around the parser and renderer anyway.

A profile is only worth what the training run resembles, so the driver trains
the addon's real configuration rather than the library's presets. The addon's
defaults — the GFM specification parser without autolink literals, rendered with
sanitizing, heading IDs and callouts on — live in `node/native/src/options.rs`,
which both crate roots compile: `lib.rs` with `mod options;` and the driver with
`#[path = "../options.rs"] mod options;`. Sharing the file is what keeps the two
from drifting, since a `cdylib` cannot be depended on as a library. From those
defaults the driver derives the four combinations the addon's entry points
reach: the default itself (`renderPolicy: 'untrusted'`), the trusted variant
with sanitizing off, the default plus every syntax switch a Node option can turn
on, and the default plus MDX. Each runs in both addon lifecycles: a fresh
allocator and renderer per document, and a retained allocator reset per document
with a retained renderer writing into its own buffer.

Train on the frozen benchmark corpus already in the repository,
`docs/reports/2026-09-14-simd-round/corpus.json.gz` — 57 real documents plus
link-scan diagnostics. `node/ferromark/scripts/build-native.mjs` expands it into
a working directory under `target/pgo/`; the corpus is not stored twice.

Make the mode opt-in through `FERROMARK_PGO=1`, off by default so local builds
stay fast, and on for the `pnpm build:native` step of the `native` job. Under
that flag the script builds the training binary with `-Cprofile-generate`, runs
it, merges the counters with `llvm-profdata` from the `llvm-tools` rustup
component, and rebuilds the addon with `-Cprofile-use` plus
`-Cllvm-args=-pgo-warn-missing-function`. A missing `llvm-profdata` fails the
build with the component to install; CI never falls back to a non-PGO addon
silently.

The training build must mirror the addon build's Cargo profile (`release-node`)
and pass `--target`, because Cargo's unit hash covers both and a profile only
applies to units whose hash matches. Measured on this checkout: with the
matching profile and triple, 247 of the 297 `ferromark` functions in the addon
receive profile data and the remaining 50 are paths the corpus never executes;
with the default `release` profile instead, all 297 are reported missing and the
build is a silent no-op.

## Coverage limits

The two musl targets have had a profile of their own since the
[amendment of 2027-01-01](#amendment-2027-01-01-train-the-musl-addons-for-their-own-triple).
This section describes the state before it.

Four PGO targets — Darwin ARM64, both GNU Linux targets and x86-64 Windows — are
built on runners of their own architecture, so the host-trained profile applies
to them. The two musl targets are cross-compiled from `x86_64` GNU runners with
cargo-zigbuild, and `aarch64-unknown-linux-musl` is a different architecture
from its runner. Their unit hash differs from the host's, so those builds carry
the profile flag but receive no profile data; they are otherwise unchanged.
The ARM64 Windows job is built without PGO (`pgo: false` in the CI matrix): on
that runner the pinned toolchain's `llvm-profdata` rejects the counters its own
instrumented binary writes (`malformed instrumentation profile data: symbol
name is empty`), so the addon stays on the plain build until a toolchain update
or a different instrumentation setting is verified there.
Collecting a profile per target would require running an instrumented binary on
each target, which needs emulation or additional runners. That is a separate
decision, not a v2.0 blocker.

## Consequences

The addon binary now depends on counts taken at build time, so two CI runs of
the same commit no longer produce identical binaries. Nothing in the pipeline
requires that: `node/scripts/verify-platform-artifact.mjs`,
`verify-release.mjs` and `verify-pack.mjs` check names, versions, sizes,
contents and the glibc baseline, not hashes. `publish.yml` builds the addons
itself from the release tag and never compares a rebuilt binary with a
published one, so a retry is free to rebuild
([ADR-0020](ADR-0020-standards-release-blueprint.md)).

Training adds an instrumented build plus about twenty seconds of training to
each of the six PGO-enabled native jobs.

## Alternatives

- **No PGO.** Leaves the largest measured gain of the three rounds unclaimed.
- **A profile per target, collected on the target.** Would also cover the musl
  builds, at the cost of emulated or additional runners and a second artifact
  hop through the workflow. Revisit if the musl targets gain weight.
- **PGO for the Rust crate.** Not possible. crates.io ships source; the consumer
  compiles it with their own flags, and a profile in the package would neither
  match their unit hashes nor their workload.

## Amendment (2026-10-03): align PGO builds with published targets

The current facade declares seven N-API targets, omitting x86-64 Darwin. The CI
and publish workflows now build exactly those seven targets. Six jobs set
`FERROMARK_PGO=1`; Windows ARM64 remains a plain build, and the two cross-compiled
musl addons receive no matching host profile data as described above. The
eight-target count in the report context describes the earlier matrix and is
historical.

## History

- 2026-10-03: Updated current target and PGO counts to match the seven published
  native packages.

## Amendment (2026-10-27): shared native packaging

Ferramenta's native tooling now owns the seven-target table used by CI and
publication. The matrix runs Linux arm64 builds on arm64 runners, including
musl cross-builds. The PGO coverage limitation still applies across libc and
Cargo unit hashes; no new coverage or performance claim is made. The product
retains its existing training corpus, matching profile/target requirement and
Windows arm64 exclusion.

## Amendment (2027-01-01): train the musl addons for their own triple

The musl jobs now build and run the training binary for the musl triple. It
links its C library statically, so the GNU runner of the same architecture runs
it without emulation, and the unit hashes match those of the addon. This removes
the coverage gap of the two musl targets described under Coverage limits, with
no additional runner and no additional training run. Windows ARM64 stays the
only published addon without a profile.

## Amendment (2027-01-01): train JSX, MDX, analysis, and passes

The training run covered HTML rendering only. The addon has gained `compileJsx`,
`compileJsxModule`, text extraction, Markdown projection, and native passes
since, and none of them had a profile. Each now runs over the same corpus after
the HTML configurations. The corpus is plain Markdown, so an authored document,
`node/native/training/sample.mdx`, adds module syntax, components, and
expressions.

A profile reaches a generic function only if the training binary instantiates it
with the same types. The JSX renderer was generic over the caller's code hooks,
which the addon implements with types the training binary can't have. It now
takes them as a trait object, so the addon and the training binary share one
copy of it. Code that a caller can parameterize has to keep to that rule to
benefit from the profile. The HTML renderer's hook path, which
`toHtmlWithRenderer` uses, still doesn't.
