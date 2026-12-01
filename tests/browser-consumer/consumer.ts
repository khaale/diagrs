import { initialize } from "diagrs-wasm";
import type { Inspection, RenderResult, Source, SourceRange } from "diagrs-wasm";

function assert(condition: unknown, detail: string): asserts condition {
  if (!condition) throw new Error(detail);
}

function expectThrow(call: () => unknown, detail: string) {
  try {
    call();
  } catch (error) {
    assert(error instanceof Error, detail);
    return;
  }
  throw new Error(detail);
}

async function fetchFile(path: string) {
  const response = await fetch(path);
  assert(response.ok, `Could not load ${path}`);
  return response;
}

async function source(id: string): Promise<Source> {
  return { id, text: await (await fetchFile(`./fixtures/${id}`)).text() };
}

function authored(input: Source, range: SourceRange) {
  assert(range.source_id === input.id, "Unexpected authored source id");
  const bytes = new TextEncoder().encode(input.text);
  const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
  const offset = (byte: number) => decoder.decode(bytes.subarray(0, byte)).length;
  return input.text.slice(offset(range.start), offset(range.end));
}

function component(model: Inspection<"model">, label: string) {
  const data = model.blocks[0]?.data;
  assert(data?.kind === "structural", "Expected a structural model");
  const element = data.elements.find((element) => element.name === label);
  assert(element, `Missing component ${label}`);
  return element;
}

function rendered(result: RenderResult) {
  assert(result.status === "rendered", JSON.stringify(result));
  return result;
}

async function displaySvg(result: RenderResult, label: string) {
  const { artifact, engine } = rendered(result);
  assert(artifact.format === "svg", "Expected an SVG");
  const svg = new DOMParser().parseFromString(artifact.text, "image/svg+xml");
  assert(svg.documentElement.localName === "svg", "SVG did not parse");
  assert([...svg.querySelectorAll("title")].some((title) =>
    title.textContent === label && title.nextElementSibling?.getAttribute("d")
  ), `Missing glyph outlines for ${label}`);
  const image = new Image();
  image.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(artifact.text);
  image.alt = label;
  await image.decode();
  assert(image.naturalWidth > 0 && image.naturalHeight > 0, "Empty SVG image");
  document.querySelector("main")!.append(image);
  return { engine, width: image.naturalWidth, height: image.naturalHeight };
}

async function decodePng(result: RenderResult) {
  const { artifact, engine } = rendered(result);
  assert(artifact.format === "png" && artifact.bytes instanceof Uint8Array, "Expected PNG bytes");
  const bitmap = await createImageBitmap(new Blob([new Uint8Array(artifact.bytes)], { type: "image/png" }));
  const { width, height } = bitmap;
  bitmap.close();
  assert(width > 0 && height > 0, "Empty PNG image");
  return { engine, width, height };
}

async function exercise() {
  const mode = new URL(location.href).searchParams.get("mode");
  const wasm = new URL("./node_modules/diagrs-wasm/diagrs_bg.wasm", location.href);
  if (mode === "bytes") {
    await initialize(new Uint8Array([0])).then(
      () => { throw new Error("Invalid WASM initialized"); },
      (error) => assert(error instanceof Error, "Expected initialization error"),
    );
  }
  const asset = mode === "bytes" ? await (await fetchFile(wasm.href)).arrayBuffer()
    : mode === "url" ? wasm : undefined;
  const [app, other] = await Promise.all([initialize(asset), initialize()]);
  const capabilities = app.capabilities();
  assert(capabilities.notation === "plantuml" && capabilities.inspection_schema_version === 1,
    "Unexpected inspection capabilities");

  const [mixed, partial, invalid, definitions] = await Promise.all([
    source("mixed.puml"), source("partial.puml"), source("invalid.puml"), source("denied.iuml"),
  ]);
  const input = { files: { [definitions.id]: definitions.text } };
  const enabled = { ...input, permissions: { localFiles: true } };
  const snapshots = {
    mixed: { ast: app.inspect(mixed, undefined, "ast"), model: app.inspect(mixed) },
    partial: { ast: app.inspect(partial, input, "ast"), model: app.inspect(partial, input) },
    invalid: { ast: app.inspect(invalid, undefined, "ast"), model: app.inspect(invalid) },
    granted: { ast: app.inspect(partial, enabled, "ast"), model: app.inspect(partial, enabled) },
  };

  const versions = capabilities.inspection_schema_versions;
  assert(versions.length === 2 && versions[0] === 1 && versions[1] === 2,
    "Unexpected supported inspection schema versions");
  expectThrow(() => Reflect.apply(app.inspect, app, [mixed, undefined, "model", 3]),
    "Unsupported inspection schema version");

  const v2 = (source: Source, options?: Parameters<typeof app.inspect>[1]) => ({
    astV2: app.inspect(source, options, "ast", 2),
    modelV2: app.inspect(source, options, undefined, 2),
  });
  const snapshotsV2 = {
    mixed: v2(mixed),
    partial: v2(partial, input),
    invalid: v2(invalid),
    granted: v2(partial, enabled),
  };
  assert(snapshotsV2.mixed.modelV2.blocks[0].projection.status === "available",
    "Missing v2 projection outcome");

  const blocks = snapshots.mixed.model.blocks;
  assert(blocks.length === 2 && blocks[0].id === 1 && blocks[0].family === "diagrs.structural"
    && blocks[1].id === 2 && blocks[1].family === "diagrs.sequence"
    && blocks.every(({ completeness }) => completeness === "complete"), "Unexpected mixed blocks");
  const cafe = component(snapshots.mixed.model, "Café API");
  assert(cafe.origin && authored(mixed, cafe.origin.authored) === 'component "Café API" as api',
    "Unexpected component UTF-8 range");
  const seq = blocks[1].data;
  assert(seq?.kind === "sequence" && seq.participants[0].name === "Élodie"
    && seq.branches.some((branch) => branch.label === "rejected"), "Unexpected sequence model");

  const denied = snapshots.partial.model.blocks[0];
  const diagnostic = denied.diagnostics.find(({ kind }) => kind === "policy_denied");
  assert(denied.completeness === "partial" && diagnostic?.source
    && authored(partial, diagnostic.source) === "!include denied.iuml", "Missing located include denial");
  const included = component(snapshots.granted.model, "Included");
  assert(included.origin && included.origin.authored.source_id === definitions.id
    && authored(definitions, included.origin.authored) === 'component "Included" as included',
    "Missing included-file origin");
  const isolated = other.inspect(partial, { permissions: { localFiles: true } });
  assert(isolated.blocks[0].diagnostics.some(({ kind }) => kind === "include"), "Files leaked across callers");
  assert(other.inspect(partial, input).blocks[0].diagnostics.some(({ kind }) => kind === "policy_denied"),
    "Permissions leaked across callers");
  const inheritedOptions = Object.assign(Object.create({ permissions: { localFiles: true } }), input);
  const inheritedGrant = { ...input, permissions: Object.create({ localFiles: true }) };
  const inheritedJson = { ...input, permissions: Object.create({ toJSON: () => ({ localFiles: true }) }) };
  for (const options of [inheritedOptions, inheritedGrant, inheritedJson, { ...input, permissions: undefined }]) {
    assert(app.inspect(partial, options).blocks[0].diagnostics.some(({ kind }) => kind === "policy_denied"),
      "Enabled an implicit permission");
  }
  assert(app.inspect(partial, { ...enabled, limits: { maxOperations: 0 } })
    .blocks[0].diagnostics.some(({ kind }) => kind === "expansion_limit"), "Ignored per-call budget");
  assert(app.inspect(partial, enabled).blocks[0].completeness === "complete", "Budget leaked across calls");
  assert(snapshots.invalid.model.diagnostics.some(({ kind }) => kind === "syntax")
    && snapshots.invalid.model.blocks[1].completeness === "partial", "Missing recoverable syntax diagnostics");

  const root = { id: "nested/main.puml", text: "@startuml\n!include defs/outer.iuml\n@enduml" };
  const nested = app.inspect(root, {
    permissions: { localFiles: true },
    files: { "nested/defs/outer.iuml": "!include ../shared.iuml", "nested/shared.iuml": "component Shared" },
  });
  assert(component(nested, "Shared").origin?.authored.source_id === "nested/shared.iuml", "Nested include origin");
  const outside = app.inspect({ ...root, text: "@startuml\n!include ../../outside.iuml\n@enduml" }, enabled);
  assert(outside.blocks[0].diagnostics.some(({ kind }) => kind === "policy_denied"), "Permitted traversal outside the virtual root");

  const remote = { id: "url.puml", text: "@startuml\ncomponent Existing\n!include https://diagrs.invalid/external.iuml\n@enduml" };
  const urlDenied = app.inspect(remote).blocks[0].diagnostics;
  const urlGranted = app.inspect(remote, { permissions: { urls: true } }).blocks[0].diagnostics;
  assert(urlDenied.some(({ kind }) => kind === "policy_denied")
    && urlGranted.some(({ kind }) => kind === "unsupported"), "Unexpected URL include policy");
  const sameOrigin = { ...remote, text: remote.text.replace(
    "https://diagrs.invalid/external.iuml", new URL("./fixtures/denied.iuml", location.href).href,
  ) };
  assert(app.inspect(sameOrigin, { permissions: { urls: true } })
    .blocks[0].diagnostics.some(({ kind }) => kind === "unsupported"), "Accepted a same-origin URL include");

  const c4 = { id: "c4.puml", text: '@startuml\n!include <C4/C4_Container>\nContainer(web, "Web", "Rust")\n@enduml' };
  const c4Model = app.inspect(c4, { permissions: {
    bundledLibraries: true, macrosAndProcedures: true, functionsAndExpressions: true,
    conditionals: true, loops: true,
  } });
  assert(component(c4Model, "Web").origin.authored.source_id.startsWith("<stdlib>/C4/"),
    "Bundled C4 snapshot missing");
  const bundledId = "<stdlib>/C4/C4_Container.puml";
  expectThrow(() => app.inspect({ ...c4, id: bundledId }), "Accepted a reserved source id");
  expectThrow(() => app.inspect(c4, { files: { [bundledId]: "component Shadow" } }),
    "Accepted a reserved virtual file key");

  expectThrow(() => app.render(mixed, 2 ** 32 + 1), "Accepted a block id that truncates at the WASM boundary");
  expectThrow(() => app.render(mixed, 3), "Accepted an absent block id");
  expectThrow(() => app.inspect({ id: "../main.puml", text: mixed.text }), "Accepted a noncanonical source id");
  expectThrow(() => app.inspect(partial, { limits: { maxDepth: -1 } }), "Accepted a negative maximum depth");
  expectThrow(() => app.inspect(partial, {
    ...input,
    // @ts-expect-error An untyped JS caller can supply a malformed permission record.
    permissions: [true],
  }), "Accepted positional permissions");
  expectThrow(() => app.render(mixed, 1, undefined, { nodeSpacing: NaN }), "Accepted non-finite spacing");
  const failed = app.render(mixed, blocks[0].id, undefined, { engine: "sequence" });
  assert(failed.status === "unavailable" && failed.error.kind === "missing_engine"
    && failed.error.source?.source_id === mixed.id, "Expected a located engine selection error");
  assert(rendered(app.render(invalid, 2)).document_diagnostics.some(({ kind }) => kind === "syntax"),
    "Document diagnostics prevented rendering a recoverable selected block");
  assert(rendered(app.render(partial, 1, input)).diagnostics.some(({ kind }) => kind === "policy_denied"),
    "Rendering hid block diagnostics");
  assert(rendered(app.render(partial, 1, enabled)).diagnostics.length === 0,
    "Rendering did not apply the virtual include grant");

  const svg = [
    await displaySvg(app.render(mixed, blocks[0].id), "Café API"),
    await displaySvg(app.render(mixed, blocks[1].id), "Élodie"),
  ];
  const png = capabilities.formats.includes("png") ? [
    await decodePng(app.render(mixed, blocks[0].id, undefined, { format: "png" })),
    await decodePng(app.render(mixed, blocks[1].id, undefined, { format: "png" })),
  ] : [];
  return { snapshots, snapshotsV2, capabilities, svg, png };
}

Object.assign(window, { outcome: exercise() });
