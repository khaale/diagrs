import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { childEnd, childStart, diagram, direct, openOrigins, paint } from "../plantuml-baseline/url-resources/origins.mjs";

export async function testUrlResources(browser, appOrigin) {
  const fixtures = await openOrigins();
  const page = await browser.newPage();
  const entry = `${appOrigin}/url-resource-tests`;
  try {
    await page.goto(entry);
    await page.evaluate(async () => {
      const { initialize } = await import("/node_modules/diagrs-wasm/index.js");
      window.urlApplication = await initialize();
    });
    const allowed = fixtures.allowed.origin;
    const denied = fixtures.denied.origin;
    const options = { permissions: { urls: true }, urlOrigins: [allowed] };
    const source = text => ({ id: "url.puml", text });
    const nested = source(diagram(`!include ${allowed}/dir/outer.iuml`));
    const inspect = (input, config) => page.evaluate(
      ([input, config]) => window.urlApplication.inspectAsync(input, config),
      [input, config],
    );
    const render = input => page.evaluate(
      ([input, config]) => window.urlApplication.renderAsync(input, 1, config),
      [input, options],
    );

    for (const config of [{ urlOrigins: [allowed] }, { permissions: { urls: true } }]) {
      const result = await inspect(nested, config);
      assert(result.blocks[0].diagnostics.some(d => d.kind === "policy_denied"));
    }
    const inherited = await page.evaluate(([input, allowed]) => {
      const config = Object.assign(Object.create({ urlOrigins: [allowed] }), { permissions: { urls: true } });
      return window.urlApplication.inspectAsync(input, config);
    }, [nested, allowed]);
    assert(inherited.blocks[0].diagnostics.some(d => d.kind === "policy_denied"));
    assert.deepEqual(fixtures.allowed.requests, []);

    const result = await inspect(nested, options);
    const child = result.blocks[0].data.elements.find(e => e.name === "Child");
    assert(child, JSON.stringify({ diagnostics: result.blocks[0].diagnostics, requests: fixtures.allowed.requests }));
    assert.equal(child.origin.authored.source_id, `${allowed}/dir/nested/child.iuml?from=https://unused.invalid`);
    assert.equal(child.origin.authored.start, childStart);
    assert.equal(child.origin.authored.end, childEnd);
    assert.deepEqual(child.origin.includes.map(site => site.source_id), ["url.puml", `${allowed}/dir/outer.iuml`]);
    assert.deepEqual(fixtures.allowed.requests, [
      "/dir/outer.iuml", "/dir/nested/child.iuml?from=https://unused.invalid",
      "/themes/puml-theme-lagoon.puml", "/themes/accents.iuml",
    ]);
    const rendered = await render(nested);
    assert.equal(rendered.status, "rendered", JSON.stringify(rendered));
    assert(rendered.artifact.text.toLowerCase().includes(paint));
    const directSource = source(direct(allowed));
    const selection = await inspect(directSource, options);
    assert.deepEqual(selection.blocks[0].data.elements.map(e => e.name).sort(), ["Child", "Existing"]);
    const eof = await inspect(source(diagram(`!include ${allowed}/unclosed.puml`)), options);
    assert.deepEqual(eof.blocks[0].data.elements.map(e => e.name).sort(), ["AtEof", "Existing"]);
    const distinct = await inspect(source(diagram(`!include ${allowed}/dir//item`)), options);
    assert.deepEqual(distinct.blocks[0].data.elements.map(e => e.name).sort(), ["Existing", "Inner", "Outer"]);
    assert.deepEqual(fixtures.allowed.requests.slice(-2), ["/dir//item", "/dir/item"]);
    const directRender = await render(directSource);
    assert.equal(directRender.status, "rendered");
    assert(directRender.artifact.text.toLowerCase().includes(paint));

    for (const [url, kind, site] of [
      [`${denied}/outside`, "policy_denied", "url.puml"],
      [`${allowed}/redirect-cross-origin`, "policy_denied", "url.puml"],
      [`${allowed}/moved`, "policy_denied", "url.puml"],
      [`${allowed}/relative-denied.iuml`, "policy_denied", `${allowed}/relative-denied.iuml`],
      [`${allowed}/dir/missing-child.iuml`, "include", `${allowed}/dir/missing-child.iuml`],
      [`${allowed}/dir/big-child.iuml`, "expansion_limit", `${allowed}/dir/big-child.iuml`],
    ]) {
      const result = await inspect(source(diagram(`!include ${url}`, true)), options);
      assert(result.blocks[0].diagnostics.some(d =>
        d.kind === kind && d.source?.source_id === site && d.source.end > d.source.start),
      JSON.stringify(result.blocks[0].diagnostics));
      assert.equal(result.blocks[1].completeness, "complete");
    }
    const beforeRedirect = fixtures.allowed.requests.length;
    const redirect = await inspect(source(diagram(`!include ${allowed}/moved`)), options);
    assert(redirect.blocks[0].diagnostics.some(d => d.kind === "policy_denied"));
    assert.deepEqual(fixtures.allowed.requests.slice(beforeRedirect), ["/moved"]);

    const beforeRetained = fixtures.allowed.requests.length;
    const retained = source(diagram([
      `!include ${allowed}/retained.puml?one`,
      `!include ${allowed}/retained.puml?two`,
    ].join("\n"), true));
    const maxed = await inspect(retained, { ...options, limits: { maxOutputBytes: 2 * 1024 * 1024 } });
    assert(maxed.blocks[0].diagnostics.some(d => d.kind === "expansion_limit"));
    assert.equal(maxed.blocks[1].completeness, "complete");
    assert.deepEqual(fixtures.allowed.requests.slice(beforeRetained), ["/retained.puml?one"]);

    const originalCount = fixtures.allowed.requests.length;
    const sync = await page.evaluate(input =>
      window.urlApplication.inspect(input, { permissions: { urls: true } }), nested);
    assert(sync.blocks[0].diagnostics.some(d => d.kind === "policy_denied"));
    const limited = await inspect(nested, { ...options, limits: { maxOperations: 0 } });
    assert(limited.blocks[0].diagnostics.some(d => d.kind === "expansion_limit"));
    assert.equal(fixtures.allowed.requests.length, originalCount);
    assert.deepEqual(fixtures.denied.requests, []);

    const artifactDirectory = process.env.DIAGRS_URL_ARTIFACTS;
    if (artifactDirectory) {
      mkdirSync(artifactDirectory, { recursive: true });
      writeFileSync(join(artifactDirectory, "browser-nested.svg"), rendered.artifact.text);
      writeFileSync(join(artifactDirectory, "browser-direct.svg"), directRender.artifact.text);
    }
    console.log("Browser HTTP URL scenarios passed (zero denied-origin requests)");
  } finally {
    await page.close();
    fixtures.close();
  }
}
