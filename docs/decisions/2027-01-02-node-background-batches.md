# Background batches in the Node package

**Status:** Accepted for the Node package

## Scope

Issue #664 asks for rendering that uses more than one core and does not block
the JavaScript thread, for builds that render hundreds or thousands of
documents. It lists batch functions for the Rust crate and for Node.js, for
HTML, JSX, text and references, with a packed buffer format and a mode that
reads files. This record covers the two parts that the measurements below
support, and says why the others are left out.

## Decision

`Renderer` gets two asynchronous methods:

- `toHtmlBatch(markdown, { concurrency }?)` renders strings or UTF-8 bytes.
- `toHtmlFiles(paths, { concurrency }?)` reads and renders UTF-8 files, named by
  paths or file URLs.

Both resolve to one HTML string per document, in input order. Each string is
what `toHtml()` of the same renderer returns for that document; for a file, for
the bytes `readFileSync(path)` returns. Nothing changes for existing calls.

**Errors.** The promise rejects with the first document in input order that
fails, whatever the threads did. The message starts with `Document <index>: ` or
with the path. HTML that is too long for a JavaScript string counts as a
failure of its document. Invalid arguments reject too; neither method throws.
They are found before any document renders, so they come first and name no
index. Besides entries of the wrong type, that covers bytes above the size limit
of the parser, with the same `TypeError` or `RangeError` as `toHtml()`.

**Inputs.** Strings and bytes are copied before the method returns, so the
caller can change them afterwards. The [rules for bytes](2026-09-24-node-bytes-input.md)
apply unchanged, because the same code reads them. Files follow the same rules
and size limits, except that their errors are plain `Error` objects: the limit
shows on a background thread, which cannot create a `RangeError`. Relative paths
get the working directory before the method returns, so a later
`process.chdir()` changes nothing. They are not normalized, except by Windows.
On Unix, the working directory and the path together must fit the system's path
limit, which `readFileSync(path)` only applies to the path. Opening files
relative to a directory handle would avoid that, but needs unsafe code or a
dependency for a rare case.
Each array entry is read once, by index.

**Panics.** napi-rs does not catch a panic in background work; it would end the
process. Each document therefore renders behind `catch_unwind`, and a panic
rejects the promise like any other failure of that document. A second
`catch_unwind` around the whole batch covers everything else.
`verify-panic-unwind.mjs` checks both on the pool thread and on helper threads.

**Threads.** A batch runs on one thread of Node's pool and on helper threads
that live as long as the batch. Each has its own renderer, built from the
options, because neither the arena nor a transform pass can be shared. There is
no permanent pool, no global configuration and no new dependency. A batch gets
one thread per 64 KiB of Markdown, or per 8 files, up to the limit. The default
limit is 4, or the number of available CPUs if that is lower.

## Measurements

2,047 README files with 8.1 MB of Markdown, Node.js 24 on an M1 Ultra (20
cores), warm file cache, without profile-guided optimization, medians of 20
rounds. "Blocked" is the longest time the event loop could not run during the
call. Every output was equal to `toHtml()`.

| Call                                | Total   | Blocked |
| ----------------------------------- | ------- | ------- |
| `toHtml()` for each string          | 27.8 ms | 27.8 ms |
| `toHtmlBatch()`                     | 14.6 ms | 5.4 ms  |
| `readFileSync()` and `toHtml()`     | 72.2 ms | 72.2 ms |
| `toHtmlFiles()`                     | 26.3 ms | 2.3 ms  |

The limit changes the two methods differently:

| `concurrency`   | 1    | 2    | 4    | 6    | 8    | 12   | 16   |
| --------------- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| `toHtmlBatch()` | 29.7 | 19.3 | 13.8 | 12.2 | 11.2 | 10.5 | 10.3 |
| `toHtmlFiles()` | 62.4 | 33.5 | 25.5 | 21.5 | 21.8 | 29.6 | 55.5 |

Reading small files does not scale with the cores here: beyond 8 threads the
files take longer again. Four threads get most of the gain of both methods and
leave cores for a bundler. Other systems were not measured.

## Left out

- **Packed buffers.** One input buffer with offsets and one output buffer
  saved about 2 ms of the batch above in a prototype. That does not pay for a
  second format that callers would have to assemble and take apart.
- **JSX, metadata, text and references.** `compileJsx()` and `transform()`
  return structures that JavaScript has to build on its own thread. They can
  follow with a measurement of their own. Until then, worker threads move them
  off the main thread.
- **Native code plugins.** The published package contains none, and the Ferriki
  highlighter cannot move between threads: every thread would load its own, at
  about 40 MB each.
- **JavaScript hooks.** They can only run on the JavaScript thread.
- **The Rust crate.** Documents are independent, so a caller's own threads, or
  Rayon, already do this with one renderer per thread. A batch function would
  add a dependency or a thread policy to the crate and nothing else.
