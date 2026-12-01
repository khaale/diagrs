import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join, resolve } from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

const here = fileURLToPath(new URL("./", import.meta.url));
const root = resolve(here, "../..");
const tarball = resolve(process.argv[2] ?? "target/browser-dist/diagrs-wasm-0.1.0.tgz");
const fixtures = ["mixed.puml", "partial.puml", "invalid.puml", "denied.iuml", "shared.puml"];
const temp = mkdtempSync(join(tmpdir(), "diagrs-browser-consumer-"));
let server;
let browser;
try {
  for (const file of ["package.json", "package-lock.json", "tsconfig.json", "index.html", "consumer.ts"]) {
    copyFileSync(join(here, file), join(temp, file));
  }
  mkdirSync(join(temp, "fixtures"));
  for (const fixture of fixtures) {
    copyFileSync(join(root, "tests/portable-inspection", fixture), join(temp, "fixtures", fixture));
  }

  for (const [source, target] of [["mixed.puml", "rich-mixed.puml"], ["component.puml", "rich-component.puml"], ["chip.png", "chip.png"]]) {
    copyFileSync(join(root, "tests/rich-text", source), join(temp, "fixtures", target));
  }
  execFileSync("npm", ["ci", "--ignore-scripts"], { cwd: temp, stdio: "inherit" });
  execFileSync("npm", ["install", "--no-save", "--ignore-scripts", tarball], {
    cwd: temp,
    stdio: "inherit",
  });
  execFileSync("npm", ["run", "check"], { cwd: temp, stdio: "inherit" });

  const require = createRequire(join(temp, "package.json"));
  const { chromium } = require("playwright");
  const Ajv2020 = require("ajv/dist/2020").default;
  const validators = [1, 2].map((version) => {
    const file = `inspection-v${version}.schema.json`;
    const schema = require(`diagrs-wasm/${file}`);
    assert.deepEqual(schema, JSON.parse(readFileSync(join(root, "crates/diagrs/schemas", file))));
    return new Ajv2020({ strictTypes: false, validateFormats: false }).compile(schema);
  });
  const native = JSON.parse(execFileSync("cargo", [
    "run", "--locked", "--quiet", "-p", "pipeline-consumer", "--example", "browser_inspection_reference",
  ], { cwd: root, encoding: "utf8" }));

  for (const version of [1, 2]) {
    const inspect = (view) => JSON.parse(execFileSync("cargo", [
      "run", "--manifest-path", join(root, "Cargo.toml"), "--locked", "--quiet",
      "-p", "diagrs-cli", "--", "inspect", "--notation", "plantuml", "--view", view,
      "--schema-version", String(version), "shared.puml",
    ], { cwd: join(temp, "fixtures"), encoding: "utf8" }));
    native[`sharedV${version}`] = { ast: inspect("ast"), model: inspect("model") };
  }

  const nativeRichSvg = execFileSync("cargo", [
    "run", "--manifest-path", join(root, "Cargo.toml"), "--locked", "--quiet",
    "-p", "diagrs-cli", "--", "render", "--notation", "plantuml", "--format", "svg", "rich-mixed.puml",
  ], { cwd: join(temp, "fixtures"), encoding: "utf8" });
  const module = "/node_modules/diagrs-wasm/";
  const staticFiles = new Map([
    ["/", "index.html"],
    ["/dist/consumer.js", "dist/consumer.js"],
    ...["index.js", "diagrs.js", "diagrs_bg.wasm"].map((file) => [module + file, module.slice(1) + file]),
    ...[...fixtures, "rich-mixed.puml", "rich-component.puml", "chip.png"].map((file) => [`/fixtures/${file}`, `fixtures/${file}`]),
  ]);
  const mediaTypes = { ".wasm": "application/wasm", ".js": "text/javascript", ".html": "text/html" };
  server = createServer((request, response) => {
    const path = new URL(request.url, "http://localhost").pathname;
    const file = staticFiles.get(path);
    if (!file) {
      response.writeHead(404).end();
      return;
    }
    response.writeHead(200, {
      "Content-Type": (mediaTypes[extname(file)] ?? "text/plain") + (file.endsWith(".wasm") ? "" : "; charset=utf-8"),
      "Cache-Control": "no-store",
    }).end(readFileSync(join(temp, file)));
  });
  await new Promise((accept, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", accept);
  });

  browser = await chromium.launch({ executablePath: process.env.BROWSER_EXECUTABLE || undefined });
  const origin = `http://127.0.0.1:${server.address().port}`;
  for (const mode of ["default", "url", "bytes"]) {
    const page = await browser.newPage();
    const seen = [];
    const unexpected = [];
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.route("**/*", (route) => {
      const url = new URL(route.request().url());
      if (url.origin === origin && staticFiles.has(url.pathname)) {
        seen.push(url.pathname);
        return route.continue();
      }
      unexpected.push(url.href);
      return route.abort();
    });
    try {
      await page.goto(`${origin}/?mode=${mode}`);
      const result = await page.evaluate(() => window.outcome);
      assert(result, "Consumer did not run");
      const nativeRich = await page.evaluate((svg) => window.richSignature(svg), nativeRichSvg);
      assert.deepEqual(result.rich, nativeRich, "Mixed Creole lines, bounds and links diverged from native");

      for (const snapshots of [result.snapshots, result.snapshotsV2]) {
        for (const [fixture, views] of Object.entries(snapshots)) {
          for (const [view, snapshot] of Object.entries(views)) {
            const validate = validators[snapshot.schema_version - 1];
            assert(validate(snapshot), `${fixture}/${view}: ${JSON.stringify(validate.errors)}`);
            assert.deepEqual(snapshot, native[fixture][view], `${fixture}/${view} diverged from native`);
          }
        }
      }
      assert.deepEqual(Object.keys(result.snapshots).sort(), Object.keys(native).sort());
      assert.deepEqual(result.capabilities.formats, ["svg", "png"]);
      assert.deepEqual(
        result.capabilities.families.map(({ family }) => family),
        native.mixed.model.blocks.map(({ family }) => family),
      );
      assert.deepEqual(result.svg.map(({ engine }) => engine), ["elk", "sequence"]);
      assert.deepEqual(result.png.map(({ engine }) => engine), ["elk", "sequence"]);
      for (const [index, dimensions] of result.svg.entries()) {
        assert(Math.abs(result.png[index].width - dimensions.width) <= 1);
        assert(Math.abs(result.png[index].height - dimensions.height) <= 1);
      }
      assert.deepEqual(await page.locator("main img").count(), 2);
      assert.deepEqual(seen.sort(), [...staticFiles.keys()].sort(), "Unexpected consumer requests");
      assert.deepEqual(unexpected, [], "Diagram execution made a request outside the consumer");
      assert.deepEqual(errors, [], "Uncaught browser errors");
      console.log(JSON.stringify({
        browser: browser.version(), mode, inspections: 2 * (Object.keys(result.snapshots).length + Object.keys(result.snapshotsV2).length),
        svg: result.svg, png: result.png, unexpectedRequests: unexpected.length,
      }));
    } finally {
      await page.close();
    }
  }
} finally {
  await browser?.close();
  if (server?.listening) await new Promise((done) => server.close(done));
  if (process.env.BROWSER_CONSUMER_KEEP) {
    console.log(`Consumer files: ${temp}`);
  } else {
    rmSync(temp, { recursive: true, force: true });
  }
}
