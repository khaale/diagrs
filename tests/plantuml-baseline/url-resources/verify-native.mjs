import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { assertDirectiveRange, childEnd, childStart, diagram, direct, openOrigins, paint } from "./origins.mjs";

const [native, shim, jar, artifacts] = process.argv.slice(2).map(path => resolve(path));
if (!native || !shim || !jar || !artifacts) {
  throw new Error("Usage: node verify-native.mjs DIAGRS PLANTUML PINNED_JAR ARTIFACT_DIRECTORY");
}
assert.equal(createHash("sha256").update(readFileSync(jar)).digest("hex"),
  "7a3eacbccd08311f14b107b1254e179adc1f81fa8bd52bbaf563a37f00ea026f");
mkdirSync(artifacts, { recursive: true });

function invoke(command, args, source, environment = {}) {
  return new Promise((accept, reject) => {
    const child = spawn(command, args, { env: { ...process.env, ...environment }, timeout: 20_000 });
    let stdout = "";
    let stderr = "";
    child.stdout.setEncoding("utf8").on("data", chunk => { stdout += chunk; });
    child.stderr.setEncoding("utf8").on("data", chunk => { stderr += chunk; });
    child.on("error", reject);
    child.on("close", code => accept({ code, stdout, stderr }));
    child.stdin.on("error", reject);
    child.stdin.end(source);
  });
}

function ok(result) {
  assert.equal(result.code, 0, result.stderr);
  return result.stdout;
}

function checkSvg(svg) {
  assert.match(svg, /<svg[ >]/);
  assert(svg.toLowerCase().includes(paint), "Missing remote theme fill");
}

const origins = await openOrigins();
try {
  const { allowed, denied } = origins;
  const nativeGrant = ["--allow-urls", "--allow-url-origin", allowed.origin];
  const shimGrant = ["--diagrs-allow", "urls", "--diagrs-url-origin", allowed.origin];
  const nativeRun = (mode, flags, source) =>
    invoke(native, [mode, "--notation", "plantuml", ...flags, "-"], source);
  const shimRender = (source, flags = shimGrant) => invoke(shim, ["-tsvg", "-pipe", ...flags], source);
  const inspect = async (source, flags = nativeGrant) => JSON.parse(ok(
    await nativeRun("inspect", ["--view", "model", ...flags], source),
  ));
  const svg = async source => ok(await nativeRun("render", ["--format", "svg", ...nativeGrant], source));
  const upstream = (source, urlAllowed = true) => invoke("java", [
    "-Djava.awt.headless=true", ...(urlAllowed ? [`-Dplantuml.allowlist.url=${allowed.origin}/`] : []),
    "-jar", jar, "-charset", "UTF-8", "-tsvg", "-pipe",
  ], source, { PLANTUML_SECURITY_PROFILE: "ALLOWLIST" });

  const moved = diagram(`!include ${allowed.origin}/moved`);
  let result = await inspect(moved, []);
  assert(result.blocks[0].diagnostics.some(d => d.kind === "policy_denied" && !d.message.includes("refused")));
  result = await inspect(moved, ["--allow-urls"]);
  assert(result.blocks[0].diagnostics.some(d => d.kind === "policy_denied" && d.message.includes("refused")));
  assert.notEqual((await shimRender(moved, [])).code, 0);
  assert.notEqual((await shimRender(moved, ["--diagrs-allow", "urls"])).code, 0);
  assert.deepEqual(allowed.requests, []);

  result = await inspect(moved);
  const child = result.blocks[0].data.elements.find(e => e.name === "Child");
  const childUrl = `${allowed.origin}/dir/nested/child.iuml?from=https://unused.invalid`;
  assert.equal(child.origin.authored.source_id, childUrl);
  assert.equal(child.origin.authored.start, childStart);
  assert.equal(child.origin.authored.end, childEnd);
  assert.deepEqual(child.origin.includes.map(site => site.source_id), ["<stdin>", `${allowed.origin}/dir/outer.iuml`]);
  assert.deepEqual(allowed.requests, [
    "/moved", "/dir/outer.iuml", "/dir/nested/child.iuml?from=https://unused.invalid",
    "/themes/puml-theme-lagoon.puml", "/themes/accents.iuml",
  ]);
  const nativeMoved = await svg(moved);
  const shimMoved = ok(await shimRender(moved));
  checkSvg(nativeMoved);
  assert.equal(shimMoved, nativeMoved);
  writeFileSync(join(artifacts, "native-nested.svg"), nativeMoved);
  writeFileSync(join(artifacts, "shim-nested.svg"), shimMoved);

  const directSource = direct(allowed.origin);
  const directModel = (await inspect(directSource)).blocks[0].data;
  assert.deepEqual(directModel.elements.map(e => e.name).sort(), ["Child", "Existing"]);
  const nativeDirect = await svg(directSource);
  const javaDirect = ok(await upstream(directSource));
  checkSvg(nativeDirect);
  checkSvg(javaDirect);
  assert(javaDirect.includes(">Child<") && javaDirect.includes(">Existing<") && !javaDirect.includes(">Unselected<"));
  assert.equal(ok(await shimRender(directSource)), nativeDirect);
  writeFileSync(join(artifacts, "native-direct.svg"), nativeDirect);
  writeFileSync(join(artifacts, "java-direct.svg"), javaDirect);

  const repeated = `@startuml\ncomponent Existing\ncomponent Child\n${[
    "!include", "!includeurl", "!include_once", "!include_many",
  ].map(keyword => `${keyword} ${allowed.origin}/repeat.iuml`).join("\n")}\n@enduml\n`;
  const repeatedModel = (await inspect(repeated)).blocks[0].data;
  assert.equal(repeatedModel.relations.length, 4);
  assert.equal((ok(await upstream(repeated)).match(/>repeated</g) ?? []).length, 4);
  const indexed = diagram(`!include ${allowed.origin}/selected.puml!1`);
  assert.deepEqual((await inspect(indexed)).blocks[0].data.elements.map(e => e.name).sort(), ["Child", "Existing"]);
  const javaIndexed = ok(await upstream(indexed));
  assert(javaIndexed.includes(">Child<") && !javaIndexed.includes(">Unselected<"));

  const defaultSelection = diagram(`!include ${allowed.origin}/selected.puml`);
  assert.deepEqual((await inspect(defaultSelection)).blocks[0].data.elements.map(e => e.name).sort(), ["Existing", "Unselected"]);
  assert(ok(await upstream(defaultSelection)).includes(">Unselected<"));
  const eof = diagram(`!include ${allowed.origin}/unclosed.puml`);
  assert.deepEqual((await inspect(eof)).blocks[0].data.elements.map(e => e.name).sort(), ["AtEof", "Existing"]);
  assert(ok(await upstream(eof)).includes(">AtEof<"));
  const absentSelection = diagram(`!include ${allowed.origin}/selected.puml!absent`);
  const absentBlock = (await inspect(absentSelection)).blocks[0];
  assert.equal(absentBlock.completeness, "partial");
  const missingSelection = absentBlock.diagnostics.find(d => d.kind === "include");
  assert(missingSelection, JSON.stringify(absentBlock.diagnostics));
  assertDirectiveRange(assert, missingSelection, absentSelection,
    `!include ${allowed.origin}/selected.puml!absent`, "<stdin>");
  const absentJava = await upstream(absentSelection);
  assert.notEqual(absentJava.code, 0);
  assert.match(absentJava.stderr, /Fatal parsing error/);

  const unframed = diagram(`!include ${childUrl}!absent`);
  assert.deepEqual((await inspect(unframed)).blocks[0].data.elements.map(e => e.name).sort(), ["Child", "Existing"]);
  assert(ok(await upstream(unframed)).includes(">Child<"));

  const beforeUnsupported = allowed.requests.length;
  const subpart = (await inspect(diagram(`!includesub ${allowed.origin}/selected.puml!part`))).blocks[0];
  assert(subpart.diagnostics.some(d => d.kind === "unsupported"));
  assert.equal(allowed.requests.length, beforeUnsupported);
  assert.notEqual((await upstream(diagram(`!includesub ${allowed.origin}/selected.puml!part`))).code, 0);
  assert.equal(allowed.requests.length, beforeUnsupported);

  const javaNested = await upstream(diagram(`!include ${allowed.origin}/dir/outer.iuml`));
  assert.notEqual(javaNested.code, 0, "Pinned Java unexpectedly rebased the relative child");
  assert(javaNested.stdout.toLowerCase().includes("cannot include"));
  const before = allowed.requests.length;
  assert.notEqual((await upstream(directSource, false)).code, 0);
  assert.equal(allowed.requests.length, before, "Java negative control made a request");

  for (const [address, kind, nestedDirective] of [
    [`${denied.origin}/outside`, "policy_denied"],
    [`${allowed.origin}/redirect-denied`, "policy_denied"],
    [`${allowed.origin}/relative-denied.iuml`, "policy_denied", `!include ${denied.origin}/nested`],
    [`${allowed.origin}/dir/missing-child.iuml`, "include", "!include missing.iuml"],
    [`${allowed.origin}/dir/big-child.iuml`, "expansion_limit", "!include big.iuml"],
    [`${allowed.origin}/dir/cycle.iuml`, "include", "!include ./nested/../cycle.iuml"],
    [`${allowed.origin}/redirect-loop`, "expansion_limit"],
  ]) {
    const directive = `!include ${address}`;
    const source = diagram(directive, true);
    result = await inspect(source);
    const diagnostic = result.blocks[0].diagnostics.find(d => d.kind === kind);
    assert(diagnostic, JSON.stringify(result.blocks[0].diagnostics));
    assertDirectiveRange(assert, diagnostic, nestedDirective ?? source, nestedDirective ?? directive,
      nestedDirective ? address : "<stdin>");
    assert.equal(result.blocks[1].completeness, "complete");
    assert.deepEqual(result.blocks[1].data.elements.map(e => e.name), ["Sibling"]);
    const shimFailure = await shimRender(source);
    assert.notEqual(shimFailure.code, 0, address);
    assert(shimFailure.stdout.includes(">Sibling<"), address);
  }
  const doubleSlash = diagram(`!include ${allowed.origin}/dir//item`);
  const distinct = (await inspect(doubleSlash)).blocks[0];
  assert.equal(distinct.completeness, "complete");
  assert.deepEqual(distinct.data.elements.map(e => e.name).sort(), ["Existing", "Inner", "Outer"]);
  const distinctSvg = ok(await shimRender(doubleSlash));
  assert(distinctSvg.includes(">Inner<") && distinctSvg.includes(">Outer<"));
  assert.deepEqual(allowed.requests.slice(-4), ["/dir//item", "/dir/item", "/dir//item", "/dir/item"]);

  const retained = ["one", "two", "three", "four"].map(name => `/retained.puml?${name}`);
  const body = retained.map(path => `!include ${allowed.origin}${path}`).join("\n");
  const maxed = await inspect(diagram(body + `\n!include ${allowed.origin}/repeat.iuml`, true));
  assert.equal(maxed.blocks[0].diagnostics.filter(d => d.kind === "expansion_limit").length, 1);
  assert.equal(maxed.blocks[1].completeness, "complete");
  assert.deepEqual(allowed.requests.slice(-4), retained, "A depleted snapshot budget must stop subsequent URL reads");

  const emptyPath = "/empty-on-first-read.iuml";
  const emptyDirective = `!include ${allowed.origin}${emptyPath}`;
  const empty = `@startuml\n${emptyDirective}\n@enduml\n`;
  const firstRender = ok(await shimRender(empty));
  assert(firstRender.includes(">(Empty)<"), "The shim must render the original empty snapshot");
  assert.equal(allowed.requests.filter(path => path === emptyPath).length, 1);
  const twoBatches = ok(await shimRender(empty + empty));
  assert(twoBatches.includes(">Changed<"), "A new input batch must get its own snapshot");
  assert.equal(allowed.requests.filter(path => path === emptyPath).length, 3);

  assert.deepEqual(denied.requests, []);
  console.log("Native CLI, shim and pinned Java URL scenarios passed (zero denied-origin requests)");
} finally {
  origins.close();
}
