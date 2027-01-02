// `Renderer.toHtmlBatch()` and `Renderer.toHtmlFiles()` render on background
// threads (`node/native/src/batch.rs`). These tests hold both to the output of
// `toHtml()` on the same renderer, whatever the number of threads.

import assert from "node:assert/strict";
import { constants } from "node:buffer";
import { once } from "node:events";
import { mkdirSync, mkdtempSync, readFileSync, rmdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import test, { after } from "node:test";
import { pathToFileURL } from "node:url";
import { Worker } from "node:worker_threads";

import { Renderer } from "../index.mjs";
import { broadCorpus, specExamples } from "./corpus.mjs";

const documents = [
  ...broadCorpus(),
  ...specExamples("commonmark-0.31.2-spec.txt"),
  ...specExamples("gfm-extensions-spec.txt"),
  "",
  "\uFEFF# Byte order mark\n",
  "“Quotes” ü 日本 🧪\n",
];

const optionSets = [
  undefined,
  {},
  {
    renderPolicy: "trusted",
    headingOffset: 1,
    headingIdPrefix: "docs-",
    linkBasePath: "/base/",
    typography: { language: "de" },
  },
  { passes: [{ kind: "emojiShortcodes" }], footnotes: false },
];

const directory = mkdtempSync(join(tmpdir(), "ferromark-batch-"));
after(() => rmSync(directory, { recursive: true }));

/**
 * Writes one file into the temporary directory.
 * @param name File name.
 * @param contents Text or bytes of the file.
 * @returns The absolute path.
 */
function file(name, contents) {
  const path = join(directory, name);
  writeFileSync(path, contents);
  return path;
}

const paths = documents.map((markdown, index) => file(`${index}.md`, markdown));

test("a batch returns what toHtml returns, in order", async () => {
  for (const options of optionSets) {
    const renderer = new Renderer(options);
    const expected = documents.map((markdown) => renderer.toHtml(markdown));
    const mixed = documents.map((markdown, index) =>
      index % 2 === 0 ? markdown : Buffer.from(markdown),
    );
    for (const concurrency of [undefined, null, 1, 2, 8, 1e9]) {
      const batchOptions = concurrency === null ? null : { concurrency };
      const [texts, files] = await Promise.all([
        renderer.toHtmlBatch(mixed, batchOptions),
        renderer.toHtmlFiles(paths, batchOptions),
      ]);
      assert.deepEqual(texts, expected);
      assert.deepEqual(files, expected);
    }
  }
});

test("empty and small batches resolve", async () => {
  const renderer = new Renderer();
  assert.deepEqual(await renderer.toHtmlBatch([]), []);
  assert.deepEqual(await renderer.toHtmlFiles([]), []);
  assert.deepEqual(await renderer.toHtmlBatch(["*a*"]), ["<p><em>a</em></p>\n"]);
});

test("the renderer stays usable while batches run", async () => {
  const renderer = new Renderer();
  const expected = documents.map((markdown) => renderer.toHtml(markdown));
  const batches = [
    renderer.toHtmlBatch(documents),
    renderer.toHtmlFiles(paths),
    renderer.toHtmlBatch(documents.toReversed()),
  ];
  const during = documents.map((markdown) => renderer.toHtml(markdown));
  const [texts, files, reversed] = await Promise.all(batches);
  assert.deepEqual(during, expected);
  assert.deepEqual(texts, expected);
  assert.deepEqual(files, expected);
  assert.deepEqual(reversed.toReversed(), expected);
});

test("a batch copies bytes before the call returns", async () => {
  const bytes = Buffer.from("before\n".repeat(20_000));
  const expected = new Renderer().toHtml(bytes);
  const pending = new Renderer().toHtmlBatch([bytes, bytes]);
  bytes.fill("x");
  assert.deepEqual(await pending, [expected, expected]);
});

test("files take URLs, relative paths and invalid UTF-8", async () => {
  const invalid = Buffer.from([0xef, 0xbb, 0xbf, 0x61, 0xff, 0xe2, 0x82, 0x0a]);
  const path = file("ünïcode name.md", invalid);
  const renderer = new Renderer();
  const expected = renderer.toHtml(readFileSync(path));
  assert.ok(expected.includes("\uFFFD\uFFFD"));
  assert.deepEqual(
    await renderer.toHtmlFiles([path, pathToFileURL(path), relative(process.cwd(), path)]),
    [expected, expected, expected],
  );
});

test("relative paths belong to the working directory of the call", async () => {
  const directories = ["first", "second"].map((name) => join(directory, name));
  for (const path of directories) {
    mkdirSync(path);
    writeFileSync(join(path, "same.md"), path);
  }
  const before = process.cwd();
  try {
    process.chdir(directories[0]);
    const pending = new Renderer().toHtmlFiles(Array.from({ length: 500 }, () => "same.md"));
    process.chdir(directories[1]);
    const html = await pending;
    assert.deepEqual([...new Set(html)], [new Renderer().toHtml(directories[0])]);
  } finally {
    process.chdir(before);
  }
});

test("paths are not normalized before they are read", async () => {
  const renderer = new Renderer();
  await assert.rejects(renderer.toHtmlFiles([""]), { message: /^: / });
  if (process.platform === "win32") return;
  const before = process.cwd();
  const gone = join(directory, "gone");
  mkdirSync(gone);
  try {
    process.chdir(directory);
    await assert.rejects(renderer.toHtmlFiles(["0.md/."]), { message: /^0\.md\/\.: / });
    // Without a working directory, a relative path must not wait for the next.
    process.chdir(gone);
    rmdirSync(gone);
    const pending = renderer.toHtmlFiles([paths[0], "0.md"]);
    process.chdir(directory);
    await assert.rejects(pending, { message: /^0\.md: / });
  } finally {
    process.chdir(before);
  }
});

test("every entry of the array counts, whatever its iterator does", async () => {
  const renderer = new Renderer();
  const html = [renderer.toHtml(documents[0]), renderer.toHtml(documents[1])];
  const sources = { toHtmlBatch: documents.slice(0, 2), toHtmlFiles: paths.slice(0, 2) };
  for (const [name, source] of Object.entries(sources)) {
    const silent = Object.assign([...source], { *[Symbol.iterator]() {} });
    assert.deepEqual(await renderer[name](silent), html);
    assert.deepEqual(await renderer[name](new Proxy(source, {})), html);
    // The first entry removes the second one, which cannot go unnoticed.
    const shrinking = [...source];
    Object.defineProperty(shrinking, 0, {
      get() {
        shrinking.length = 1;
        return source[0];
      },
    });
    await assert.rejects(renderer[name](shrinking), TypeError);
  }
});

test("the first failing document rejects the batch", async () => {
  const renderer = new Renderer();
  const invalid = `${"> ".repeat(150)}nested too deeply`;
  const reason = message(() => renderer.toHtml(invalid));
  const valid = Array.from({ length: 400 }, (_, index) => `# ${index}\n\n${"text ".repeat(200)}`);

  for (const concurrency of [1, 8]) {
    const texts = valid.with(390, invalid).with(150, invalid).with(151, invalid);
    await assert.rejects(renderer.toHtmlBatch(texts, { concurrency }), {
      name: "Error",
      message: `Document 150: ${reason}`,
    });

    const broken = file("broken.md", invalid);
    const missing = join(directory, "missing.md");
    const files = Array.from({ length: 400 }, () => paths[0]);
    await assert.rejects(
      renderer.toHtmlFiles(files.with(20, broken).with(21, missing), { concurrency }),
      { name: "Error", message: `${broken}: ${reason}` },
    );
    await assert.rejects(
      renderer.toHtmlFiles(files.with(20, missing).with(21, broken), { concurrency }),
      (error) => error instanceof Error && error.message.startsWith(`${missing}: `),
    );
    await assert.rejects(renderer.toHtmlFiles([directory], { concurrency }), Error);
  }
  // A failed batch leaves nothing behind.
  assert.deepEqual(await renderer.toHtmlBatch(["*a*"]), ["<p><em>a</em></p>\n"]);
});

/**
 * @param call Function that throws.
 * @returns The message of its error.
 */
function message(call) {
  try {
    call();
  } catch (error) {
    return error.message;
  }
  throw new Error("expected an error");
}

test("HTML too long for a string is a failure of its document", async () => {
  // Each heading repeats the prefix in its `id`.
  const renderer = new Renderer({ headingIdPrefix: "x".repeat(2 ** 20) });
  const headings = (count) => Array.from({ length: count }, (_, index) => `# ${index}\n`).join("");
  const long = headings(constants.MAX_STRING_LENGTH / 2 ** 20 + 1);
  const invalid = `${"> ".repeat(150)}nested too deeply`;
  const reason = message(() => renderer.toHtml(long));
  await assert.rejects(renderer.toHtmlBatch(["a", long, invalid]), {
    message: `Document 1: ${reason}`,
  });
});

test("invalid arguments reject with a TypeError", async () => {
  const renderer = new Renderer();
  for (const name of ["toHtmlBatch", "toHtmlFiles"]) {
    for (const value of [undefined, null, "a.md", new Set(["a.md"]), { length: 1 }]) {
      await assert.rejects(renderer[name](value), TypeError);
    }
    for (const value of [[42], ["", null], Array.from({ length: 1 }), [{}]]) {
      await assert.rejects(renderer[name](value), TypeError);
    }
    for (const concurrency of [0, -1, 1.5, Number.NaN, Number.POSITIVE_INFINITY, "2"]) {
      await assert.rejects(renderer[name]([], { concurrency }), TypeError);
    }
    await assert.rejects(renderer[name]([], { threads: 2 }), {
      name: "TypeError",
      message: 'unknown batch option "threads"',
    });
    await assert.rejects(renderer[name]([], 2), TypeError);
  }
  await assert.rejects(renderer.toHtmlFiles([new URL("https://example.org/a.md")]), TypeError);
});

// Arguments are checked before any document renders, so an earlier document
// that would fail does not matter.
test("invalid entries come before documents that fail", async (t) => {
  const renderer = new Renderer();
  const invalid = `${"> ".repeat(150)}nested too deeply`;
  await assert.rejects(renderer.toHtmlBatch([invalid, 42]), { code: "ERR_INVALID_ARG_TYPE" });
  let bytes;
  try {
    // Zero-filled pages are only mapped, and the addon reads none of them.
    bytes = new Uint8Array(2 ** 32);
  } catch {
    t.skip("cannot allocate a 4 GiB Uint8Array here");
    return;
  }
  await assert.rejects(renderer.toHtmlBatch([invalid, bytes]), {
    name: "RangeError",
    code: "ERR_OUT_OF_RANGE",
  });
});

// A helper thread has a smaller stack than the main thread. The parser's limit
// of 100 levels has to hold there, too.
test("the deepest nesting renders on every thread", async () => {
  const renderer = new Renderer();
  const nested = ["> ", "- ", "1. ", "> - "].map(
    (marker) => `${marker.repeat(Math.floor(195 / marker.length))}${"*a **b ".repeat(40)}`,
  );
  const batch = Array.from({ length: 64 }, (_, index) =>
    index % 2 === 0 ? nested[(index / 2) % nested.length] : "text\n\n".repeat(20_000),
  );
  const expected = batch.map((markdown) => renderer.toHtml(markdown));
  assert.deepEqual(await renderer.toHtmlBatch(batch, { concurrency: 8 }), expected);
});

test("a worker can end while its batch runs", async () => {
  const worker = new Worker(
    `
      const { parentPort, workerData } = require("node:worker_threads");
      import(workerData.facade).then(({ Renderer }) => {
        const batches = Array.from({ length: 8 }, () =>
          new Renderer().toHtmlBatch(workerData.documents),
        );
        parentPort.postMessage("started");
        return Promise.all(batches);
      });
    `,
    {
      eval: true,
      workerData: {
        facade: new URL("../index.mjs", import.meta.url).href,
        documents: [...documents, ...documents, ...documents],
      },
    },
  );
  await once(worker, "message");
  await worker.terminate();
  const html = await new Renderer().toHtmlBatch(documents);
  assert.equal(html.length, documents.length);
});
