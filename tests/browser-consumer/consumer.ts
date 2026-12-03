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

function richSignature(svg: string) {
  const document = new DOMParser().parseFromString(svg, "image/svg+xml");
  assert(document.documentElement.localName === "svg", "Rich SVG did not parse");
  const values = (value: string | null) => (value?.match(/-?\d+(?:\.\d+)?/g) ?? []).map((n) => Math.round(Number(n) * 1000) / 1000);
  return {
    bounds: values(document.documentElement.getAttribute("viewBox")),
    runs: [...document.querySelectorAll("title")].filter((title) => title.nextElementSibling?.localName === "path").map((title) => ({
      text: title.textContent,
      position: values(title.parentElement?.parentElement?.getAttribute("transform") ?? null),
      color: title.parentElement?.parentElement?.getAttribute("fill"),
    })),
    links: [...document.querySelectorAll("a")].map((link) => ({
      target: link.getAttribute("href"),
      rect: [link.querySelector("rect")?.getAttribute("width"), link.querySelector("rect")?.getAttribute("height")].map((n) => values(n ?? null)[0]),
    })),
    images: [...document.querySelectorAll("image")].map((image) => ({
      bounds: ["x", "y", "width", "height"].map((key) => values(image.getAttribute(key))[0]),
      position: values(image.parentElement?.getAttribute("transform") ?? null),
      data: image.getAttribute("href") ?? image.getAttribute("xlink:href"),
    })),
  };
}

declare global {
  interface Window {
    richSignature: typeof richSignature;
  }
}
window.richSignature = richSignature;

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
  assert(capabilities.inspection_schema_versions.join(",") === "1,2", "Missing schema versions");

  const [mixed, partial, invalid, definitions, shared, behavioral, structuralUml] = await Promise.all([
    source("mixed.puml"), source("partial.puml"), source("invalid.puml"), source("denied.iuml"), source("shared.puml"), source("m8-mixed.puml"), source("m7p-mixed.puml"),
  ]);
  const input = { files: { [definitions.id]: definitions.text } };
  const enabled = { ...input, permissions: { localFiles: true } };
  const data = await Promise.all(["interleaved", "nested", "array", "recovery", "yaml-nested"]
    .map((name) => source(`data-${name}.puml`)));
  const snapshots = {
    mixed: { ast: app.inspect(mixed, undefined, "ast"), model: app.inspect(mixed) },
    partial: { ast: app.inspect(partial, input, "ast"), model: app.inspect(partial, input) },
    invalid: { ast: app.inspect(invalid, undefined, "ast"), model: app.inspect(invalid) },
    granted: { ast: app.inspect(partial, enabled, "ast"), model: app.inspect(partial, enabled) },
    sharedV1: { ast: app.inspect(shared, undefined, "ast", 1), model: app.inspect(shared) },
    sharedV2: { ast: app.inspect(shared, undefined, "ast", 2), model: app.inspect(shared, undefined, undefined, 2) },
    structuralUmlV1: { ast: app.inspect(structuralUml, undefined, "ast"), model: app.inspect(structuralUml) },
    structuralUmlV2: {
      ast: app.inspect(structuralUml, undefined, "ast", 2), model: app.inspect(structuralUml, undefined, undefined, 2),
    },
    behavioralV1: { ast: app.inspect(behavioral, undefined, "ast"), model: app.inspect(behavioral) },
    behavioralV2: {
      ast: app.inspect(behavioral, undefined, "ast", 2), model: app.inspect(behavioral, undefined, undefined, 2),
    },
  };

  const dataSnapshots = Object.fromEntries(data.flatMap((input) => [
    [`${input.id}V1`, { ast: app.inspect(input, undefined, "ast", 1), model: app.inspect(input) }],
    [`${input.id}V2`, { ast: app.inspect(input, undefined, "ast", 2), model: app.inspect(input, undefined, undefined, 2) }],
  ]));
  const [files, nestedJson, arrayJson, recovery, nestedYaml] = data;
  for (const [input, block, label] of [
    [files, 1, "same.txt"], [nestedJson, 1, "clé"], [arrayJson, 1, "second"],
    [recovery, 2, "next.txt"], [nestedYaml, 1, 'été "quoted" # data'],
  ] as const) {
    const svg = await displaySvg(app.render(input, block, undefined, { engine: "outline" }), label);
    const png = await decodePng(app.render(input, block, undefined, { format: "png" }));
    assert(svg.engine === "outline" && png.engine === svg.engine
      && Math.abs(svg.width - png.width) <= 1 && Math.abs(svg.height - png.height) <= 1,
      "Data SVG and PNG disagree");
  }
  const malformed = app.inspect(recovery, undefined, "model", 2).blocks[0];
  assert(malformed.projection.status === "missing_model" && malformed.diagnostics[0].source
    && authored(recovery, malformed.diagnostics[0].source) === "]"
    && app.render(recovery, 1).status === "unavailable", "Malformed JSON lost its authored diagnosis");

  for (const version of capabilities.inspection_schema_versions) {
    const inspection = app.inspect(shared, undefined, "ast", version);
    assert(inspection.view === "ast" && inspection.schema_version === version,
      "Could not select an advertised version");
  }
  const explicitV1: Inspection<"model"> = app.inspect(shared, undefined, undefined, 1);
  assert(explicitV1.schema_version === 1 && explicitV1.view === "model",
    "Could not explicitly select v1 with the default view");

  const [componentAst, sequenceAst] = snapshots.sharedV2.ast.blocks.map(({ data }) => data);
  assert(componentAst?.kind === "plantuml_ast" && sequenceAst?.kind === "plantuml_ast",
    "Expected PlantUML payloads for both shared AST blocks");
  const componentDeclaration = componentAst.nodes.find(({ syntax }) =>
    syntax.kind === "declaration" && syntax.alias === "api");
  assert(componentDeclaration?.syntax.kind === "declaration"
    && componentDeclaration.syntax.color === "#bada55"
    && componentDeclaration.syntax.stereotypes[0] === "critical", "Missing structural declaration fields");
  assert(componentDeclaration.origin
    && authored(shared, componentDeclaration.origin.authored) === componentDeclaration.text,
    "Wrong authored range for the styled component");
  const participant = sequenceAst.nodes.find(({ syntax }) =>
    syntax.kind === "participant" && syntax.alias === "client");
  assert(participant?.syntax.kind === "participant" && participant.syntax.color === "#aabbcc"
    && participant.syntax.stereotypes[0] === "external", "Missing sequence declaration fields");
  const note = sequenceAst.nodes.some(({ syntax }) => syntax.kind === "shared"
    && syntax.command.kind === "annotation" && syntax.command.annotation_kind === "note"
    && syntax.command.targets.join(",") === "client,Ledger");
  assert(note, "Missing shared note payload");
  assert(snapshots.sharedV1.ast.blocks[0].data?.nodes.some(({ syntax }) => syntax.kind === "recovery"),
    "Missing v1 fallback for shared syntax");
  expectThrow(() => Reflect.apply(app.inspect, app, [shared, undefined, "ast", 2 ** 32 + 2]),
    "Accepted a schema version that truncates at the WASM boundary");

  const [state, activity, timing] = snapshots.behavioralV2.model.blocks.map(({ data }) => data);
  assert(state?.kind === "state" && state.transitions[0].from.kind === "initial", "Expected an initial state transition");
  assert(activity?.kind === "activity" && activity.nodes[1].fact.kind === "action", "Expected a recovered activity");
  assert(timing?.kind === "timing" && timing.events[1].time === 20, "Expected a recovered timing event");
  assert(snapshots.behavioralV1.model.blocks.slice(0, 3).every(({ data }) => data === null),
    "Expected closed v1 model projections");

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
  const refusedUrl = ({ kind, message }: { kind: string; message: string }) =>
    kind === "policy_denied" && message.includes("destination refused by resolver");
  assert(urlDenied.some(({ kind }) => kind === "policy_denied")
    && !urlDenied.some(refusedUrl) && urlGranted.some(refusedUrl), "Unexpected URL include policy");
  const sameOrigin = { ...remote, text: remote.text.replace(
    "https://diagrs.invalid/external.iuml", new URL("./fixtures/denied.iuml", location.href).href,
  ) };
  assert(app.inspect(sameOrigin, { permissions: { urls: true } })
    .blocks[0].diagnostics.some(refusedUrl), "Accepted a same-origin URL include");

  const c4 = { id: "c4.puml", text: '@startuml\n!include <C4/C4_Container>\nContainer(web, "Web", "Rust")\n@enduml' };
  const c4Permissions = {
    bundledLibraries: true, macrosAndProcedures: true, functionsAndExpressions: true,
    conditionals: true, loops: true,
  };
  const c4Model = app.inspect(c4, { permissions: c4Permissions });
  assert(component(c4Model, "Web").origin.authored.source_id.startsWith("<stdlib>/C4/"),
    "Bundled C4 snapshot missing");
  const bundledId = "<stdlib>/C4/C4_Container.puml";
  expectThrow(() => app.inspect({ ...c4, id: bundledId }), "Accepted a reserved source id");
  expectThrow(() => app.inspect(c4, { files: { [bundledId]: "component Shadow" } }),
    "Accepted a reserved virtual file key");

  const taggedC4 = await source("c4-tag-order.puml");
  const taggedModel = app.inspect(taggedC4, { permissions: c4Permissions });
  assert(taggedModel.blocks[0].completeness === "complete", "Tagged C4 was incomplete");
  const reader = component(taggedModel, "Reader");
  assert(reader.roles.join("+") === "verified+internal+person", "Lost C4 role order");
  const untaggedC4 = { ...taggedC4, text: taggedC4.text.replace(', $tags="verified+internal"', "") };
  assert(component(app.inspect(untaggedC4, { permissions: c4Permissions }), "Reader").id === reader.id,
    "C4 tags changed the reader identity");
  const readerCall = reader.origin.invocations[0]?.site;
  assert(readerCall && authored(taggedC4, readerCall) ===
    'Person(U, Reader, $descr="Reads, writes", $tags="verified+internal")', "Lost C4 call origin");
  const taggedRender = rendered(app.render(taggedC4, 1, { permissions: c4Permissions }));
  assert(taggedRender.artifact.format === "svg", "Expected tagged C4 SVG");
  const tagSvg = new DOMParser().parseFromString(taggedRender.artifact.text, "image/svg+xml");
  assert([...tagSvg.querySelectorAll("title")].some((item) =>
    item.textContent === "«verified» «internal» «person»"), "Lost rendered C4 tag order");
  const deniedC4 = app.inspect(taggedC4, { permissions: { ...c4Permissions, loops: false } });
  assert(deniedC4.blocks[0].diagnostics.some(({ kind, message }) =>
    kind === "policy_denied" && message.endsWith("loops")), "Tagged C4 accepted without loops grant");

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

  const [mixedActivity, styledActivity] = await Promise.all([
    source("mixed-sequence-activity.puml"), source("activity-style.puml"),
  ]);
  const [sequenceBlock, activityBlock] = app.inspect(mixedActivity, undefined, "model", 2).blocks;
  assert(sequenceBlock.family === "diagrs.sequence" && activityBlock.family === "diagrs.activity",
    "Activity did not retain its own block selection");
  const partialActivity = rendered(app.render(behavioral, 2));
  assert(partialActivity.engine === "activity" && partialActivity.completeness === "partial"
    && partialActivity.diagnostics.some(({ source }) => source?.source_id === behavioral.id),
    "Recovering Activity render omitted the partial status or located diagnostics");
  assert(partialActivity.artifact.format === "svg" && partialActivity.artifact.text.includes("Before"),
    "Partial Activity preview lost its supported action");
  const styled = rendered(app.render(styledActivity, 1, undefined, { engine: "activity" }));
  assert(styled.completeness === "complete" && styled.artifact.format === "svg"
    && styled.artifact.text.includes('#eff6ff') && styled.artifact.text.includes('#1d4ed8'),
    "Styled Activity did not retain authored colors");

  const svg = [
    await displaySvg(app.render(mixed, blocks[0].id), "Café API"),
    await displaySvg(app.render(mixed, blocks[1].id), "Élodie"),
    await displaySvg(app.render(mixedActivity, sequenceBlock.id), "request"),
    await displaySvg(app.render(mixedActivity, activityBlock.id), "Process request"),
    await displaySvg(styled, "ready?"),
  ];
  const png = capabilities.formats.includes("png") ? [
    await decodePng(app.render(mixed, blocks[0].id, undefined, { format: "png" })),
    await decodePng(app.render(mixed, blocks[1].id, undefined, { format: "png" })),
    await decodePng(app.render(mixedActivity, sequenceBlock.id, undefined, { format: "png" })),
    await decodePng(app.render(mixedActivity, activityBlock.id, undefined, { format: "png" })),
    await decodePng(app.render(styledActivity, 1, undefined, { engine: "activity", format: "png" })),
  ] : [];
  const flat = { id: "flat.puml", text: "@startuml\n[Client] --> [Server] : request\n@enduml\n" };
  const candidate = rendered(app.render(flat, 1));
  assert(candidate.engine === "graphviz-rust" && candidate.artifact.format === "svg",
    "Expected portable Graphviz on an ordinary flat PlantUML graph");
  const authoredElk = { ...flat, text: flat.text.replace("@startuml\n", "@startuml\n!pragma layout elk\n") };
  assert(rendered(app.render(authoredElk, 1)).engine === "elk", "Ignored authored ELK");
  const forced = rendered(app.render(authoredElk, 1, undefined, { engine: "graphviz-rust" }));
  assert(forced.artifact.format === "svg" && forced.artifact.text === candidate.artifact.text,
    "One-call Graphviz override changed SVG or lost to authored ELK");
  const flatPng = await decodePng(app.render(flat, 1, undefined, { format: "png" }));
  assert(flatPng.engine === "graphviz-rust" && flatPng.width > 0 && flatPng.height > 0,
    "Portable Graphviz PNG did not decode");
  const layouts = [
    ["classic-classes.puml", "revise"],
    ["classic-components.puml", "submit"],
    ["classic-annotated.puml", "Record transfer"],
  ] as const;
  const digest = async (bytes: Uint8Array<ArrayBuffer>) =>
    Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", bytes)),
      (byte) => byte.toString(16).padStart(2, "0")).join("");
  const classic = Object.fromEntries(await Promise.all(layouts.map(async ([file, label]) => {
    const input = await source(file);
    const svg = rendered(app.render(input, 1));
    const png = rendered(app.render(input, 1, undefined, { format: "png" }));
    assert(svg.engine === "graphviz-rust" && png.engine === svg.engine,
      `Unexpected structural default for ${file}`);
    assert(svg.artifact.format === "svg" && svg.artifact.text.includes(`<title>${label}</title>`),
      `Missing ${label} in ${file}`);
    assert(png.artifact.format === "png", `Missing PNG for ${file}`);
    await decodePng(png);
    return [file, {
      svg: await digest(new TextEncoder().encode(svg.artifact.text)),
      png: await digest(new Uint8Array(png.artifact.bytes)),
    }];
  })));
  const invalidLayout = app.render(flat, 1, undefined, { rankSpacing: -1 });
  assert(invalidLayout.status === "unavailable" && invalidLayout.error.kind === "layout"
    && invalidLayout.error.message.includes("graphviz-rust"), "Missing selected engine on layout failure");

  const wide = await source("classic-wide-styled.puml");
  assert(rendered(app.render(wide, 1)).engine === "graphviz-rust", "Wide SVG changed engines");
  const oversized = app.render(wide, 1, undefined, { format: "png" });
  assert(oversized.status === "unavailable" && oversized.error.kind === "export"
    && oversized.error.message.includes("raster limit"), "Oversized default PNG did not report the raster limit");
  assert((await decodePng(app.render(wide, 1, undefined, { engine: "elk", format: "png" }))).engine === "elk",
    "Explicit ELK did not rasterize the wide fixture");

  const selectedObject = rendered(app.render(structuralUml, 2));
  assert(selectedObject.completeness === "complete" && selectedObject.artifact.format === "svg"
    && selectedObject.artifact.text.includes("checks out"), "Mixed input lost its independent Object preview");
  const recoveringClass = rendered(app.render(structuralUml, 1));
  assert(recoveringClass.completeness === "partial"
    && recoveringClass.diagnostics.some(({ source }) => source && authored(structuralUml, source) === "Child --> Missing"),
    "Mixed input lost its located Class diagnostic");
  const umlFixtures = [
    ["class-details", "Concrete", "graphviz-rust"],
    ["class-packages", "Invoice lifecycle", "graphviz-rust"],
    ["m7p-object", "Café cart", "graphviz-rust"],
    ["m7p-use-case", "«include»", "graphviz-rust"],
    ["m7p-deployment", "checkout.wasm", "graphviz-rust"],
    ["state-transitions", "open [allowed] / audit", "elk"],
    ["timing-events", "request", "timing"],
  ] as const;
  const uml = await Promise.all(umlFixtures.map(async ([fixture, label, engine]) => {
    const input = await source(`${fixture}.puml`);
    const supported = await displaySvg(app.render(input, 1), label);
    const raster = await decodePng(app.render(input, 1, undefined, { format: "png" }));
    assert(supported.engine === engine && raster.engine === engine
      && Math.abs(raster.width - supported.width) <= 1 && Math.abs(raster.height - supported.height) <= 1,
      `Unexpected engine or artifact dimensions for ${fixture}`);
    if (fixture === "class-details") {
      const remaining = rendered(app.render(input, 2));
      assert(remaining.completeness === "complete" && remaining.artifact.format === "svg"
        && remaining.artifact.text.includes("before()") && remaining.artifact.text.includes("after(item : Item)"),
        "Selected Class block lost an operation around the quoted brace");
    }
    return { fixture, svg: supported, png: raster };
  }));
  const [richSource, richComponent, chip] = await Promise.all([
    source("rich-mixed.puml"), source("rich-component.puml"),
    fetchFile("/fixtures/chip.png").then(async (response) => [...new Uint8Array(await response.arrayBuffer())]),
  ]);
  const result = rendered(app.render(richSource, 1));
  assert(result.artifact.format === "svg", "Expected rich SVG");
  const rich = richSignature(result.artifact.text);
  assert(rich.runs.some((run) => run.text === "large" && run.color === "#ff0000"), "Missing styled glyph run");
  assert(rich.links.length === 1 && rich.links[0].target === "https://example.test/a?x=1&y=2", "Expected passive HTTPS link");
  const richPng = await decodePng(app.render(richSource, 1, undefined, { format: "png" }));
  assert(richPng.width === Math.ceil(rich.bounds[2]) && richPng.height === Math.ceil(rich.bounds[3]), "Rich PNG and SVG bounds differ");
  const imageOptions = { images: { "chip.png": chip } };
  assert(rendered(app.render(richComponent, 1, imageOptions)).diagnostics.some(({ kind }) => kind === "policy_denied"), "Image lacked a located denial");
  const allowed = rendered(app.render(richComponent, 1, { ...imageOptions, permissions: { localFiles: true } }));
  assert(allowed.diagnostics.length === 0 && allowed.artifact.format === "svg" && allowed.artifact.text.includes('width="16" height="12"'),
    "Virtual image did not participate in measurement");

  const binaryFixture = async (file: string) =>
    [...new Uint8Array(await (await fetchFile(`/fixtures/${file}`)).arrayBuffer())];
  const [resourcesSource, attributesSource, artworkSource, jpeg, gif, vector, webpBytes] = await Promise.all([
    source("resources.puml"), source("image-attributes.puml"), source("artwork.puml"),
    binaryFixture("chip.jpg"), binaryFixture("chip.gif"), binaryFixture("chip-vector.svg"), binaryFixture("chip.webp"),
  ]);
  const resourceAst = app.inspect(resourcesSource, undefined, "ast", 2);
  assert(resourceAst.blocks[0].projection.status === "available", "Compressed sprite v2 AST was rejected");
  const imageSnapshots = { images: {
    "chip.png": chip, "chip.jpg": jpeg, "chip.gif": gif, "chip-vector.svg": vector, "chip.webp": webpBytes,
  } };
  const deniedResources = rendered(app.render(resourcesSource, 1, imageSnapshots));
  assert(deniedResources.diagnostics.filter(({ kind }) => kind === "policy_denied").length === 4,
    "Unpermitted JPEG/GIF did not report all four uses");
  const resourceOptions = { ...imageSnapshots, permissions: { localFiles: true } };
  const resourceSignature = async (src: Source, block = 1) => {
    const result = rendered(app.render(src, block, resourceOptions));
    assert(result.diagnostics.length === 0 && result.artifact.format === "svg", "Resource SVG failed");
    const signature = richSignature(result.artifact.text);
    const raster = await decodePng(app.render(src, block, resourceOptions, { format: "png" }));
    assert(raster.width === Math.ceil(signature.bounds[2]) && raster.height === Math.ceil(signature.bounds[3]),
      "Resource PNG and SVG bounds differ");
    return signature;
  };
  const resources = await resourceSignature(resourcesSource);
  assert(resources.images.length === 4 && resources.links[0]?.target === "https://example.test/guide",
    "Missing authorized raster or passive link");
  const imageAttributes = await resourceSignature(attributesSource);
  assert(imageAttributes.images.length === 3, "Missing aligned images");
  const artwork = await resourceSignature(artworkSource);
  assert(artwork.images.filter(({data}) => data?.startsWith("data:image/svg+xml;base64,")).length === 2,
    "Missing validated SVG artwork snapshots");
  const [webpSource, activityCreoleSource, componentShapesSource] = await Promise.all([
    source("webp.puml"), source("activity.puml"), source("component-shapes.puml"),
  ]);
  const webpDenied = rendered(app.render(webpSource, 1, { ...imageSnapshots, permissions: { urls: true } }));
  assert(webpDenied.diagnostics.filter(({ kind }) => kind === "policy_denied").length === 3,
    "WebP inline and sprite reads must require a local grant");
  const webp = await resourceSignature(webpSource);
  assert(webp.images.length === 4 && webp.images.every(({data}) => data?.startsWith("data:image/png;base64,")),
    "WebP artwork was not converted to bounded PNG snapshots");
  const activityCreole = await resourceSignature(activityCreoleSource);
  const componentShapesCreole = await resourceSignature(componentShapesSource);
  assert(activityCreole.runs.some(({text}) => text === "Rule Title") && activityCreole.images.length === 1,
    "Activity Creole blocks did not reach the shared text renderer");
  const activityNotes = await source("activity-annotations.puml");
  const activityNotesAst = app.inspect(activityNotes, resourceOptions, "ast", 2);
  const activityNotesModel = app.inspect(activityNotes, resourceOptions, "model", 2);
  assert([activityNotesAst, activityNotesModel].every(({blocks}) =>
    blocks.length === 2 && blocks.every(({family, projection, diagnostics}) =>
      family === "diagrs.activity" && projection.status === "available" && diagnostics.length === 0)),
    "Current and legacy Activity annotations must preserve both portable projections");
  const notes = await resourceSignature(activityNotes);
  assert(notes.images.length === 2 && notes.links[0]?.target === "https://example.test/guide"
    && notes.runs.some(({text}) => text === "Conditional summary"),
    "Activity notes lost granted images, their link or the conditional label");
  const legacyNotes = await resourceSignature(activityNotes, 2);
  assert(legacyNotes.images.length === 0
    && legacyNotes.runs.some(({text}) => text === "Legacy left"),
    "Legacy Activity inherited an image or lost its note");

  const standalone = await source("standalone-comments.puml");
  const literal = await fetchFile("/fixtures/standalone-literal.txt").then((response) => response.text());
  const standaloneFiles = { files: { "standalone-literal.txt": literal } };
  const deniedStandalone = app.inspect(standalone, standaloneFiles, "ast", 2).blocks[0];
  assert(deniedStandalone.diagnostics.some(({kind, source}) =>
    kind === "policy_denied" && source?.source_id === standalone.id),
    "A denied standalone include must retain its authored site");
  const standaloneOptions = { ...standaloneFiles, permissions: { localFiles: true } };
  const standaloneAst = app.inspect(standalone, standaloneOptions, "ast", 2).blocks[0];
  const standaloneData = standaloneAst.data;
  assert(standaloneData?.kind === "plantuml_ast", "Expected standalone PlantUML syntax");
  const includedLine = standaloneData.nodes.find(({text}) => text === literal.trimEnd());
  const includeSite = includedLine?.origin?.includes[0];
  assert(standaloneAst.projection.status === "available" && standaloneAst.diagnostics.length === 0
    && includedLine?.origin?.authored.source_id === "standalone-literal.txt"
    && includeSite && authored(standalone, includeSite) === "!include standalone-literal.txt",
    "The standalone include must expose its literal syntax in portable inspection");
  const standaloneSvg = rendered(app.render(standalone, 1, standaloneOptions));
  assert(standaloneSvg.artifact.format === "svg", "Expected standalone Creole SVG");
  const standaloneSignature = richSignature(standaloneSvg.artifact.text);
  assert(standaloneSignature.images.length === 0 && standaloneSignature.links.length === 0
    && standaloneSignature.runs.some(({text}) => text === "!literal text"),
    "Included code created an active reference or lost a following sibling");
  assert(componentShapesCreole.runs.some(({text}) => text === "Small heading"),
    "Missing heading inside a typed component shape");
  const spriteSource = await source("file-sprites.puml");
  const spriteAst = app.inspect(spriteSource, undefined, "ast", 2);
  const deniedSprites = rendered(app.render(spriteSource, 1, { ...imageSnapshots, permissions: { urls: true } }));
  assert(deniedSprites.diagnostics.filter(({ kind }) => kind === "policy_denied").length === 2,
    "File sprite declarations must require the local grant");
  const fileSpriteSequence = await resourceSignature(spriteSource);
  const fileSpriteStructural = await resourceSignature(spriteSource, 2);
  assert(fileSpriteSequence.images.length === 4 && fileSpriteStructural.images.length === 3,
    "File sprites failed to render scaled and repeated references");
  const returnSource = await source("colored-returns.puml");
  const returnAst = app.inspect(returnSource, undefined, "ast", 2);
  const colored = rendered(app.render(returnSource, 1));
  assert(colored.diagnostics.length === 0 && colored.artifact.format === "svg", "Colored returns failed");
  const coloredReturn = richSignature(colored.artifact.text);
  const coloredPaths = new DOMParser().parseFromString(colored.artifact.text, "image/svg+xml");
  assert(coloredPaths.querySelector('[stroke="#ff00ff"]') && coloredPaths.querySelector('[fill="#ff00ff"]'),
    "Color must paint both the return line and arrowhead");
  const coloredPng = await decodePng(app.render(returnSource, 1, undefined, { format: "png" }));
  assert(coloredPng.width === Math.ceil(coloredReturn.bounds[2]) && coloredPng.height === Math.ceil(coloredReturn.bounds[3]),
    "Colored return PNG and SVG bounds differ");
  const delaySource = await source("delay-return.puml");
  const delayAst = app.inspect(delaySource, undefined, "ast", 2);
  assert(delayAst.blocks[0].projection.status === "available", "Delay and return v2 AST was rejected");
  const delayRendered = rendered(app.render(delaySource, 1));
  assert(delayRendered.diagnostics.length === 0 && delayRendered.artifact.format === "svg",
    "Delay and return rendering failed");
  const delayReturn = richSignature(delayRendered.artifact.text);
  assert(delayReturn.runs.some(({text}) => text === "long delay") && delayReturn.images.length === 1,
    "Missing styled delay or return emoji");
  const delayPng = await decodePng(app.render(delaySource, 1, undefined, { format: "png" }));
  assert(delayPng.width === Math.ceil(delayReturn.bounds[2]) && delayPng.height === Math.ceil(delayReturn.bounds[3]),
    "Delay and return PNG and SVG bounds differ");
  const remoteJpeg = "https://example.test/chip.jpg";
  const splitSource = { ...resourcesSource, text: resourcesSource.text.replaceAll("chip.jpg", remoteJpeg) };
  for (const localFiles of [false, true]) {
    const split = rendered(app.render(splitSource, 1, {
      ...imageSnapshots,
      permissions: { urls: true, localFiles },
    }));
    const localImageCount = localFiles ? 2 : 0;
    assert(split.diagnostics.filter(({ kind }) => kind === "policy_denied").length === 4 - localImageCount,
      "The WASM resolver should still deny URL images and gate virtual files independently");
    assert(split.artifact.format === "svg" && richSignature(split.artifact.text).images.length === localImageCount,
      "The URL grant affected virtual image resolution");
  }
  const linked = rendered(app.render(await source("linked-card.puml"), 1));
  assert(linked.artifact.format === "svg", "Expected linked card SVG");
  const links = [...new DOMParser().parseFromString(linked.artifact.text, "image/svg+xml").querySelectorAll("a")];
  const frame = links.find((link) => link.getAttribute("href") === "https://example.test/frame");
  const inline = links.find((link) => link.getAttribute("href") === "https://example.test/inline");
  assert(frame?.querySelector('rect[fill="#add8e6"]'), "Object link must wrap the normal card");
  assert(inline?.querySelector('rect[pointer-events="all"]') && !inline.closest('a a'), "Inline link must remain independently clickable");
  const emojiSource = await source("unicode-emoji.puml");
  const emoji = rendered(app.render(emojiSource, 1));
  assert(emoji.diagnostics.length === 0 && emoji.artifact.format === "svg", "Literal emoji failed with default grants");
  const unicodeEmoji = richSignature(emoji.artifact.text);
  assert(unicodeEmoji.images.length === 41 && unicodeEmoji.links.some(({target}) => target === "https://example.test/guide") && unicodeEmoji.images.some(({bounds, data}) =>
    bounds[2] === 20 && bounds[3] === 20 && data?.startsWith("data:image/svg+xml;base64,")),
    "Offline emoji artwork did not participate in styled measurement");
  const bundledEmoji = rendered(app.render(emojiSource, 1, { permissions: { bundledLibraries: true } }));
  assert(bundledEmoji.artifact.format === "svg" && bundledEmoji.artifact.text === emoji.artifact.text,
    "The bundled-library grant changed literal emoji rendering");
  const emojiPng = await decodePng(app.render(emojiSource, 1, undefined, { format: "png" }));
  assert(emojiPng.width === Math.ceil(unicodeEmoji.bounds[2]) && emojiPng.height === Math.ceil(unicodeEmoji.bounds[3]),
    "Literal emoji PNG and SVG bounds differ");
  return { snapshots: { ...snapshots, ...dataSnapshots }, snapshotsV2, capabilities, svg, png, uml, classic, rich, resources, imageAttributes, artwork, resourceAst,
    delayReturn, delayAst, spriteAst, fileSpriteSequence, fileSpriteStructural, returnAst, coloredReturn,
    webp, activityCreole, componentShapesCreole, unicodeEmoji };
}

Object.assign(window, { outcome: exercise() });
