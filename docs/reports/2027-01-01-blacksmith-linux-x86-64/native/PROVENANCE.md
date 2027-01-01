# Source and build provenance

The [Blacksmith benchmark run](https://github.com/sebastian-software/ferromark/actions/runs/53203508513) used an isolated committed checkout. The workflow checked out `7a20dbc7e4c01d39cc6ce284fe00cf5bcfefbd55` for the harness and exported the measured revisions with `git archive`; working-tree sources are never built.

| Engine | Pin |
| --- | --- |
| Ferromark v2 | `7a20dbc7e4c01d39cc6ce284fe00cf5bcfefbd55` |
| Ferromark v1 | `4e151415a15c67e9d3735f719b0bed3e25d8cff8` |
| OX-Content | `24ffb2577c8ffeac3bff19fdeaa4d2c854b667e2` (archive SHA-256 `0565643e88a5583f71f61ac1c857f0b96dc3c778d769e821c351f8638d592acf`) |
| md4c | `7fc1815a5eeba2af7d6120a76202bf59f3b6e6e4` |
| Bun | `9749a871ac9f4fec0bc51eea60116890314e5e37` |
| pulldown-cmark | 0.13.6 from the seeded lock |

This report records the comparison pins above; older reports retain their own pins. [restore.py](restore.py) restored the sources from their upstream URLs and checked the OX and Highway archive checksums ([restore.json](restore.json)).

## Build conditions

- Host: AMD EPYC, 15.4 GB RAM, Linux 6.6.141; `x86_64-unknown-linux-gnu`.
- Rust: `rustc 1.102.0-nightly (5f4effd57 2026-11-13)`, LLVM 23.1.5, the pinned `nightly-2026-11-14` required by the native Bun integration.
- C/C++: `Ubuntu clang version 18.1.3 (1ubuntu1)`. Linker: `/usr/bin/ld: GNU ld (GNU Binutils for Ubuntu) 2.42`.
- `RUSTFLAGS`: `-C target-cpu=generic`; optimization level 3, fat LTO, 1 codegen unit, panic abort. No PGO in the default build.
- C/C++ flags and the md4c allocator redirection are the ones in `harness/prepare.py`, identical on both platforms.
- Executable SHA-256: `2a3b2ab7558fdc3c915bddd8c87f0655804d36cd4c1f8f1cb1246e13097f593c`.
- Final Cargo lock SHA-256: `f232ac22d04bab286fdd768a9a0afcf3c6788e7eecc5aa254890bbdbd624becb`.

### Platform differences

Recorded per build in `build.json` under `platform`:

| Aspect | macOS (Apple Silicon) | Linux (x86-64) |
| --- | --- | --- |
| C/C++ compiler | clang, clang++ (Apple clang) | clang, clang++ (the system's default) |
| C++ runtime | libc++, the only C++ runtime Apple clang links | libstdc++, clang's default C++ runtime on Linux |
| Rust link driver and linker | rustc default `cc` (Apple clang) with the system ld64; environment unchanged | clang through CARGO_TARGET_<host>_LINKER with the system GNU ld, not rustc's bundled rust-lld |
| Stack bound for Bun's recursion check | pthread_get_stackaddr_np and pthread_get_stacksize_np | pthread_getattr_np and pthread_attr_getstack |
| Bun Highway platform branch | OS(DARWIN): Highway memmem replaces libc memmem through an assembler alias | OS(LINUX): Highway memmem replaces libc memmem through a weak alias |
| `-C target-cpu=generic` | generic AArch64 (NEON) | x86-64 baseline (SSE2); engines with runtime detection still select SSSE3/AVX2 paths |
| Highway targets | runtime dispatch; SVE list disabled as in Bun | runtime dispatch over the x86 targets; the SVE list has no effect |
| PGO training-binary stubs | one shared list; the measured executable links none of them | the same list; GNU ld needs more of it than ld64 |

Bun's own Linux release build also gives its allocator the names `malloc` and `operator new` for the whole executable. The harness does not, on either platform: every engine already allocates through Bun's allocator, Rust through its global allocator and md4c through `md4c_alloc.h`, and one allocator configuration keeps the platforms comparable. The runner's transparent huge page mode is in [host.txt](host.txt).

### The lock was seeded, not replayed with `--locked`

The build seeded Cargo with `benchmarks/native-comparison/Cargo.lock` through `--lockfile`/`--bun-lock` because the v2 path package's version line differs from that lock. `CARGO_NET_OFFLINE=true` and `--offline` kept the build itself offline, and `prepare.py` fails if Cargo resolves any registry package outside the union of the engine locks. All 49 resolved registry packages are identical to the seed lock in name, version, and checksum.

## Source audit

`harness/audit_sources.py` checked the exported sources against the pinned Git blobs and the checksummed archives ([source-audit.json.gz](source-audit.json.gz)):

- v1: 35 files, 0 mismatches
- v2: 211 files, 0 mismatches
- bun: 7448 files, 0 mismatches
- md4c: 10 files, 0 mismatches
- ox-content: 446 files, 0 mismatches
- highway archive: 278 files, 0 mismatches

## Measurement conditions

No other benchmark process was started while `run.py` was timing. Load averages and hypervisor steal per process round:

| Round | Start (UTC) | End | Load before | Load after | Steal |
| ---: | --- | --- | ---: | ---: | ---: |
| 1 | 22:50:03 | 22:50:49 | 1.64 | 1.30 | 0.01% |
| 2 | 22:50:49 | 22:51:34 | 1.30 | 1.19 | 0.01% |
| 3 | 22:51:34 | 22:52:19 | 1.19 | 1.09 | 0.00% |

Thermal and clock readings, where the virtual machine exposes them, are in `run.json`.

## Reproduction

Follow the harness README's reproduction commands on a Linux x86-64 host with clang and `--ferromark-v2-revision 7a20dbc7e4c01d39cc6ce284fe00cf5bcfefbd55`, using this report's `restore.py` in an empty cache directory.
