import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join, resolve } from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath, pathToFileURL } from "node:url";
import { testUrlResources } from "./url-resources.mjs";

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
  const c4TagFixture = "c4-tag-order.puml";
  fixtures.push(c4TagFixture);
  copyFileSync(join(root, "tests/pipeline-consumer/fixtures/library-preprocessing", c4TagFixture),
    join(temp, "fixtures", c4TagFixture));

  const uml = ["class-details", "m7p-object", "m7p-use-case", "m7p-deployment", "state-transitions", "timing-events"];
  for (const name of ["m8-mixed", "m7p-mixed", "mixed-sequence-activity", "activity-style", ...uml]) {
    fixtures.push(`${name}.puml`);
    copyFileSync(join(root, `tests/plantuml-baseline/cases/${name}/input.puml`),
      join(temp, `fixtures/${name}.puml`));
  }

  const dataFixtures = ["interleaved", "nested", "array", "recovery"].map((name) => `data-${name}.puml`);
  for (const file of dataFixtures) {
    fixtures.push(file);
    copyFileSync(join(root, "tests/plantuml-files-json", file.slice(5)), join(temp, "fixtures", file));
  }
  const yamlFixture = "data-yaml-nested.puml";
  fixtures.push(yamlFixture);
  dataFixtures.push(yamlFixture);
  copyFileSync(join(root, "tests/plantuml-yaml/nested.puml"), join(temp, "fixtures", yamlFixture));
  fixtures.push("class-packages.puml");
  copyFileSync(join(root, "tests/pipeline-consumer/fixtures/uml/class-packages.puml"),
    join(temp, "fixtures/class-packages.puml"));

  const classic = ["classes", "components", "annotated"];
  for (const name of [...classic, "wide-styled"]) {
    const file = `classic-${name}.puml`;
    fixtures.push(file);
    copyFileSync(join(root, `tests/pipeline-consumer/fixtures/classic-layout/${name}.puml`),
      join(temp, "fixtures", file));
  }

  const richFixtures = [
    ["mixed.puml", "rich-mixed.puml"], ["component.puml", "rich-component.puml"],
    ...["chip.png", "chip.jpg", "chip.gif", "chip-vector.svg", "image-attributes.puml",
      "resources.puml", "artwork.puml", "file-sprites.puml", "delay-return.puml", "colored-returns.puml",
      "linked-card.puml", "chip.webp", "webp.puml", "activity.puml", "component-shapes.puml", "unicode-emoji.puml",
      "activity-annotations.puml", "standalone-comments.puml", "standalone-literal.txt"]
      .map((file) => [file, file]),
  ];
  for (const [source, target] of richFixtures) {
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

  let nativeResourceAst;
  let nativeDelayAst;
  let nativeSpriteAst;
  let nativeReturnAst;
  for (const version of [1, 2]) {
    const inspect = (view, file) => JSON.parse(execFileSync("cargo", [
      "run", "--manifest-path", join(root, "Cargo.toml"), "--locked", "--quiet",
      "-p", "diagrs-cli", "--", "inspect", "--notation", "plantuml", "--view", view,
      "--schema-version", String(version), file,
    ], { cwd: join(temp, "fixtures"), encoding: "utf8" }));
    for (const [name, file] of [["shared", "shared.puml"], ["behavioral", "m8-mixed.puml"], ["structuralUml", "m7p-mixed.puml"]]) {
      native[`${name}V${version}`] = { ast: inspect("ast", file), model: inspect("model", file) };
    }
    for (const file of dataFixtures) {
      native[`${file}V${version}`] = { ast: inspect("ast", file), model: inspect("model", file) };
    }
    if (version === 2) {
      nativeResourceAst = inspect("ast", "resources.puml");
      nativeDelayAst = inspect("ast", "delay-return.puml");
      nativeSpriteAst = inspect("ast", "file-sprites.puml");
      nativeReturnAst = inspect("ast", "colored-returns.puml");
    }
  }

  const nativeRichSvg = (file, ...flags) => execFileSync("cargo", [
    "run", "--manifest-path", join(root, "Cargo.toml"), "--locked", "--quiet",
    "-p", "diagrs-cli", "--", "render", "--notation", "plantuml", "--format", "svg", ...flags, file,
  ], { cwd: join(temp, "fixtures"), encoding: "utf8" });
  const nativeRichSources = {
    rich: nativeRichSvg("rich-mixed.puml"),
    resources: nativeRichSvg("resources.puml", "--allow-local", "."),
    imageAttributes: nativeRichSvg("image-attributes.puml", "--allow-local", "."),
    artwork: nativeRichSvg("artwork.puml", "--allow-local", "."),
    delayReturn: nativeRichSvg("delay-return.puml"),
    fileSpriteSequence: nativeRichSvg("file-sprites.puml", "--allow-local", ".", "--block", "1"),
    fileSpriteStructural: nativeRichSvg("file-sprites.puml", "--allow-local", ".", "--block", "2"),
    coloredReturn: nativeRichSvg("colored-returns.puml"),
    unicodeEmoji: nativeRichSvg("unicode-emoji.puml"),
    webp: nativeRichSvg("webp.puml", "--allow-local", "."),
    activityCreole: nativeRichSvg("activity.puml", "--allow-local", "."),
    componentShapesCreole: nativeRichSvg("component-shapes.puml"),
  };
  const nativeClassic = Object.fromEntries(classic.map((name) => {
    const file = `classic-${name}.puml`;
    const digests = Object.fromEntries(["svg", "png"].map((format) => {
      const bytes = execFileSync("cargo", [
        "run", "--manifest-path", join(root, "Cargo.toml"), "--locked", "--quiet",
        "-p", "diagrs-cli", "--", "render", "--notation", "plantuml", "--format", format, file,
      ], { cwd: join(temp, "fixtures") });
      return [format, createHash("sha256").update(bytes).digest("hex")];
    }));
    return [file, digests];
  }));
  const module = "/node_modules/diagrs-wasm/";
  const staticFiles = new Map([
    ["/", "index.html"],
    ["/dist/consumer.js", "dist/consumer.js"],
    ...["index.js", "diagrs.js", "diagrs_bg.wasm"].map((file) => [module + file, module.slice(1) + file]),
    ...[...fixtures, ...richFixtures.map(([, file]) => file)].map((file) => [`/fixtures/${file}`, `fixtures/${file}`]),
  ]);
  const mediaTypes = { ".wasm": "application/wasm", ".js": "text/javascript", ".html": "text/html" };
  server = createServer((request, response) => {
    const path = new URL(request.url, "http://localhost").pathname;
    if (path === "/url-resource-tests") {
      return response.writeHead(200, { "Content-Type": "text/html" }).end("<!doctype html>");
    }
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
  await testUrlResources(browser, origin);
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
      for (const [key, svg] of Object.entries(nativeRichSources)) {
        const nativeRich = await page.evaluate((svg) => window.richSignature(svg), svg);
        assert.deepEqual(result[key], nativeRich, `${key} Creole runs, bounds, links or images diverged from native`);
      }
      assert(validators[1](result.resourceAst), JSON.stringify(validators[1].errors));
      assert.deepEqual(result.resourceAst, nativeResourceAst, "Compressed sprite v2 AST diverged from native");
      assert(validators[1](result.delayAst), JSON.stringify(validators[1].errors));
      assert.deepEqual(result.delayAst, nativeDelayAst, "Delay and return v2 AST diverged from native");
      assert(validators[1](result.spriteAst), JSON.stringify(validators[1].errors));
      assert.deepEqual(result.spriteAst, nativeSpriteAst, "File sprite v2 AST diverged from native");
      assert(validators[1](result.returnAst), JSON.stringify(validators[1].errors));
      assert.deepEqual(result.returnAst, nativeReturnAst, "Colored return v2 AST diverged from native");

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
      assert.equal(result.uml.length, 7);
      assert.deepEqual(result.classic, nativeClassic, "Default structural SVG/PNG differed from native");
      assert.deepEqual(result.capabilities.formats, ["svg", "png"]);
      assert.deepEqual(
        result.capabilities.families.map(({ family }) => family),
        [
          "diagrs.structural", "diagrs.sequence", "diagrs.activity", "diagrs.state", "diagrs.timing",
          "diagrs.structural.class", "diagrs.structural.object", "diagrs.structural.use-case", "diagrs.structural.deployment",
          "diagrs.files", "diagrs.structured-data",
        ],
      );
      const structuralEngines = ["elk", "graphviz-rust"];
      assert.deepEqual(
        result.capabilities.families.map(({ engines }) => engines),
        [structuralEngines, ["sequence"], ["activity"], ["elk"], ["timing"],
          structuralEngines, structuralEngines, structuralEngines, structuralEngines,
          ["outline"], ["outline"]],
      );
      assert.deepEqual(result.svg.map(({ engine }) => engine), ["graphviz-rust", "sequence", "sequence", "activity", "activity"]);
      assert.deepEqual(result.png.map(({ engine }) => engine), ["graphviz-rust", "sequence", "sequence", "activity", "activity"]);
      for (const [index, dimensions] of result.svg.entries()) {
        assert(Math.abs(result.png[index].width - dimensions.width) <= 1);
        assert(Math.abs(result.png[index].height - dimensions.height) <= 1);
      }
      assert.equal(await page.locator("main img").count(), result.svg.length + result.uml.length + dataFixtures.length);
      assert.deepEqual(seen.sort(), [...staticFiles.keys()].sort(), "Unexpected consumer requests");
      assert.deepEqual(unexpected, [], "Diagram execution made a request outside the consumer");
      assert.deepEqual(errors, [], "Uncaught browser errors");
      console.log(JSON.stringify({
        browser: browser.version(), mode, inspections: 2 * (Object.keys(result.snapshots).length + Object.keys(result.snapshotsV2).length),
        svg: result.svg, png: result.png, uml: result.uml, unexpectedRequests: unexpected.length,
      }));
    } finally {
      await page.close();
    }
  }
  const gallery = join(root, "docs/compatibility/examples");
  const metadataRoot = join(root, "tests/compatibility-examples/cases");
  const cases = readdirSync(metadataRoot).filter((file) => file.endsWith(".json"))
    .map((file) => JSON.parse(readFileSync(join(metadataRoot, file), "utf8")));
  const blockCount = cases.reduce((total, fixture) => total + fixture.previews.length, 0);
  const galleryPage = await browser.newPage();
  try {
    await galleryPage.addInitScript(() => { window.print = () => { document.body.dataset.printReady = "true"; }; });
    await galleryPage.goto(pathToFileURL(join(gallery, "index.html")).href);
    assert.deepEqual((await galleryPage.locator("article").evaluateAll((cards) => cards.map((card) => card.id))).sort(),
      cases.map((fixture) => fixture.id).sort());
    assert.equal(await galleryPage.locator(".sheet").count(), blockCount);
    const sheets = await galleryPage.locator(".sheet").evaluateAll((sections) => sections.map((section) =>
      [...section.querySelectorAll("img")].map((image) => ({
        src: image.getAttribute("src"),
        column: Number.parseFloat(image.style.getPropertyValue("--column")),
        print: Number.parseFloat(image.style.getPropertyValue("--print")),
        dimensions: image.closest("figure").querySelector('[title="Native SVG dimensions"]').textContent,
      })),
    ));
    for (const sheet of sheets) {
      const extents = sheet.map(({ src }) => readFileSync(join(gallery, src), "utf8").match(/viewBox="[^"]+"/)[0]
        .slice(9, -1).split(/\s+/).slice(2).map(Number));
      for (const [index, image] of sheet.entries()) {
        const [width, height] = extents[index];
        const [displayWidth, displayHeight] = image.dimensions.split(" × ").map(Number);
        assert(Math.abs(displayWidth - width) <= 0.5 && Math.abs(displayHeight - height) <= 0.5);
        assert(Math.abs(image.column - 100 * width / Math.max(...extents.map(([w]) => w))) < 0.00001);
        assert(Math.abs(image.print - 220 * width / Math.max(...extents.map(([, h]) => h))) < 0.00001);
      }
    }
    await galleryPage.locator("#search").fill("creole");
    const creoleCount = cases.filter(({ id, title, description }) =>
      `${id} ${title} ${description}`.toLowerCase().includes("creole")).length;
    assert.equal(await galleryPage.locator("article:not([hidden])").count(), creoleCount);
    await galleryPage.locator("#search").fill("");
    await galleryPage.locator("#export").click();
    await galleryPage.locator('body[data-print-ready="true"]').waitFor();
    const pdf = await galleryPage.pdf({ preferCSSPageSize: true });
    const pages = Array.from(pdf.toString("latin1").matchAll(/\/Type\s*\/Page\b/g)).length;
    assert.equal(pages, blockCount, "Print gallery should have one sheet per diagram block");
    console.log(JSON.stringify({ galleryCases: cases.length, galleryBlocks: blockCount, printedPages: pages }));
  } finally {
    await galleryPage.close();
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
