import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtemp, readdir, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = new URL("../../../", import.meta.url);
const buildScriptUrl = new URL("build-native.mjs", import.meta.url);
const [cargoToml, buildScript] = await Promise.all([
  readFile(new URL("Cargo.toml", root), "utf8"),
  readFile(buildScriptUrl, "utf8"),
]);

const profile = cargoToml.match(/^\[profile\.release-node\]$([\s\S]*?)(?=^\[|(?![\s\S]))/m);

assert.ok(profile, "Cargo.toml must define the release-node profile at the workspace root");
assert.match(profile[1], /^inherits = "release"$/m);
assert.match(profile[1], /^panic = "unwind"$/m);
assert.match(
  buildScript,
  /profile:\s*['"]release-node['"],/,
  "the native package builder must select Cargo's release-node profile",
);

const cargo = spawnSync(
  "cargo",
  [
    "rustc",
    "--locked",
    "--package",
    "ferromark-node",
    "--profile",
    "release-node",
    "--lib",
    "--",
    "--print",
    "cfg",
  ],
  { cwd: root, encoding: "utf8" },
);

assert.ifError(cargo.error);
assert.equal(cargo.status, 0, `Could not inspect the Node cdylib panic strategy:\n${cargo.stderr}`);
assert.match(
  cargo.stdout,
  /^panic="unwind"$/m,
  "the release-node cdylib must compile with panic=unwind",
);

const outputDir = await mkdtemp(join(tmpdir(), "ferromark-panic-unwind-"));

try {
  const build = spawnSync(process.execPath, [fileURLToPath(buildScriptUrl)], {
    cwd: fileURLToPath(new URL("./", buildScriptUrl)),
    encoding: "utf8",
    env: {
      ...process.env,
      FERROMARK_PGO: "0",
      FERROMARK_NAPI_FEATURES: "panic-test",
      FERROMARK_NATIVE_OUTPUT_DIR: outputDir,
    },
  });

  assert.ifError(build.error);
  assert.equal(
    build.status,
    0,
    `Could not build the panic-unwind verification addon:\n${build.stderr}`,
  );

  const outputFiles = await readdir(outputDir);
  const nativeBinding = outputFiles.find((file) => file.endsWith(".node"));
  assert.ok(nativeBinding, "the panic-unwind verification build did not produce a .node addon");

  const panicCheck = spawnSync(
    process.execPath,
    [
      "--input-type=module",
      "--eval",
      `import { createRequire } from 'node:module';\nconst addon = createRequire(import.meta.url)(${JSON.stringify(join(outputDir, nativeBinding))});\ntry { addon.testPanicUnwind(); } catch (error) { if (error instanceof Error && error.message.includes('ferromark N-API panic-unwind verification')) process.exit(0); }\nprocess.exit(1);`,
    ],
    { encoding: "utf8" },
  );

  assert.ifError(panicCheck.error);
  assert.equal(
    panicCheck.status,
    0,
    `a panic in the Node cdylib was not translated to a JavaScript Error:\n${panicCheck.stderr}`,
  );

  // One-shot calls without options render on a renderer each thread keeps
  // (node/native/src/default_renderer.rs). A panic while a call holds it must
  // still reach JavaScript as an Error, and later calls must render as a fresh
  // renderer does. Exit codes: 2 no error, 3 another error, 4 wrong HTML.
  const keptRendererCheck = spawnSync(
    process.execPath,
    [
      "--input-type=module",
      "--eval",
      `import { createRequire } from 'node:module';
const addon = createRequire(import.meta.url)(${JSON.stringify(join(outputDir, nativeBinding))});
const documents = ['# Same\\n\\n# Same\\n', '[a]\\n\\n[a]: /u\\n', '> [!NOTE]\\n> x\\n', ''];
for (const markdown of documents) {
  addon.toHtml(markdown);
  for (let attempt = 0; attempt < 2; attempt++) {
    try {
      addon.testPanicInDefaultRenderer(markdown);
      process.exit(2);
    } catch (error) {
      if (!(error instanceof Error && error.message.includes('in the kept renderer'))) process.exit(3);
    }
  }
  const expected = new addon.Renderer().toHtml(markdown);
  if (addon.toHtml(markdown) !== expected) process.exit(4);
  if (addon.toHtmlBuffer(markdown).toString('utf8') !== expected) process.exit(4);
}`,
    ],
    { encoding: "utf8" },
  );

  assert.ifError(keptRendererCheck.error);
  assert.equal(
    keptRendererCheck.status,
    0,
    `a panic in the kept one-shot renderer was not contained:\n${keptRendererCheck.stderr}`,
  );

  // A batch renders on background threads (node/native/src/batch.rs), where
  // napi-rs catches no panic. One must reject the promise with the document it
  // belongs to, on the pool thread as on a helper thread, and later batches
  // must work. Exit codes: 2 no error, 3 another error, 4 wrong HTML.
  const batchCheck = spawnSync(
    process.execPath,
    [
      "--input-type=module",
      "--eval",
      `import { createRequire } from 'node:module';
const addon = createRequire(import.meta.url)(${JSON.stringify(join(outputDir, nativeBinding))});
const renderer = new addon.Renderer();
const documents = Array.from({ length: 400 }, () => 'text '.repeat(400));
const html = documents.map((markdown) => renderer.toHtml(markdown));
for (const concurrency of [1, 2, 8]) {
  for (const index of [0, 1, 200, 399]) {
    const batch = documents.with(index, 'ferromark N-API panic-unwind verification');
    try {
      await renderer.toHtmlBatch(batch, concurrency);
      process.exit(2);
    } catch (error) {
      const expected = 'Document ' + index + ': ';
      if (!(error instanceof Error && error.message.startsWith(expected) && error.message.includes('panic-unwind'))) process.exit(3);
    }
  }
  // Outside a document, on every thread of the batch.
  try {
    await renderer.toHtmlBatch(documents.with(0, 'ferromark N-API panic-unwind verification of a thread'), concurrency);
    process.exit(2);
  } catch (error) {
    if (!(error instanceof Error && error.message.includes('of a thread'))) process.exit(3);
  }
  const after = await renderer.toHtmlBatch(documents, concurrency);
  if (after.length !== html.length || after.some((value, index) => value !== html[index])) process.exit(4);
}`,
    ],
    { encoding: "utf8" },
  );

  assert.ifError(batchCheck.error);
  assert.equal(batchCheck.status, 0, `a panic in a batch was not contained:\n${batchCheck.stderr}`);
} finally {
  await rm(outputDir, { force: true, recursive: true });
}
