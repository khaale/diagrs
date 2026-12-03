import init, { inspect, render, UrlSession } from "./diagrs.js";

let ready;

// Copy API records into plain data before encoding, excluding inherited properties and JSON hooks.
function ownData(value) {
  if (value === null || value === undefined || typeof value === "string" ||
      typeof value === "boolean" || Number.isFinite(value)) {
    return value;
  }
  if (Array.isArray(value)) {
    return ownArray(value, item => Number.isInteger(item) && item >= 0 && item <= 255,
      "Expected a dense array of image bytes");
  }
  if (typeof value !== "object") {
    throw new TypeError("Expected plain input data");
  }
  const record = Object.create(null);
  for (const [key, field] of Object.entries(value)) {
    record[key] = ownData(field);
  }
  return record;
}

function ownArray(value, valid, message) {
  if (!Array.isArray(value)) throw new TypeError(message);
  const items = Object.setPrototypeOf([], null);
  for (let index = 0; index < value.length; index++) {
    const item = Object.getOwnPropertyDescriptor(value, index)?.value;
    if (!valid(item)) throw new TypeError(message);
    items[index] = item;
  }
  return items;
}

function input(value) {
  if (value === undefined) throw new TypeError("Expected an input value");
  return JSON.stringify(ownData(value));
}

async function loadUrl({ url, maxBytes }, deadline) {
  const controller = new AbortController();
  const remaining = deadline - performance.now();
  if (remaining <= 0) return ["missing"];
  const timeout = setTimeout(() => controller.abort(), remaining);
  try {
    const response = await fetch(url, {
      credentials: "omit",
      redirect: "manual",
      referrerPolicy: "no-referrer",
      signal: controller.signal,
    });
    if (response.type === "opaqueredirect" || response.redirected) return ["denied"];
    if (!response.ok) return ["missing"];
    if (Number(response.headers.get("content-length")) > maxBytes) return ["limit"];
    if (!response.body) return ["ok", ""];
    const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
    const reader = response.body.getReader();
    let bytes = 0;
    let text = "";
    for (;;) {
      const { done, value } = await reader.read();
      if (done) return ["ok", text + decoder.decode()];
      bytes += value.byteLength;
      if (bytes > maxBytes) return ["limit"];
      text += decoder.decode(value, { stream: true });
    }
  } catch {
    return ["missing"];
  } finally {
    clearTimeout(timeout);
    controller.abort();
  }
}

async function withUrls(source, options, execute) {
  const { urlOrigins = [], ...inputs } = { ...options };
  const origins = ownArray(urlOrigins, item => typeof item === "string",
    "Expected a dense array of HTTP(S) origins");
  const session = new UrlSession(input(source), input(inputs), JSON.stringify(origins));
  const deadline = performance.now() + 5000;
  try {
    for (let pending = session.next(); pending; pending = session.next()) {
      session.reply(...await loadUrl(pending, deadline));
    }
    return execute(session);
  } finally {
    session.free();
  }
}

function checkSchemaVersion(schemaVersion) {
  if (schemaVersion !== 1 && schemaVersion !== 2) {
    throw new RangeError("Unsupported inspection schema version");
  }
}

function checkBlockId(blockId) {
  if (!Number.isInteger(blockId) || blockId < 1 || blockId > 0xffffffff) {
    throw new RangeError("Expected a positive 32-bit block id");
  }
}

/** Initialize the browser build once per loaded ES module. */
export async function initialize(module) {
  ready ??= init({ module_or_path: module }).catch((error) => {
    ready = undefined;
    throw error;
  });
  await ready;
  return {
    capabilities() {
      return {
        notation: "plantuml",
        inspection_schema_version: 1,
        inspection_schema_versions: [1, 2],
        families: [
          { family: "diagrs.structural", diagram: "component", engines: ["elk", "graphviz-rust"] },
          { family: "diagrs.sequence", diagram: "sequence", engines: ["sequence"] },
          { family: "diagrs.activity", diagram: "activity", engines: ["activity"] },
          { family: "diagrs.state", diagram: "state", engines: ["elk"] },
          { family: "diagrs.timing", diagram: "timing", engines: ["timing"] },
          { family: "diagrs.structural.class", diagram: "class", engines: ["elk", "graphviz-rust"] },
          { family: "diagrs.structural.object", diagram: "object", engines: ["elk", "graphviz-rust"] },
          { family: "diagrs.structural.use-case", diagram: "use_case", engines: ["elk", "graphviz-rust"] },
          { family: "diagrs.structural.deployment", diagram: "deployment", engines: ["elk", "graphviz-rust"] },
          { family: "diagrs.files", diagram: "files", engines: ["outline"] },
          { family: "diagrs.structured-data", diagram: "json", engines: ["outline"] },
        ],
        formats: ["svg", "png"],
      };
    },
    inspect(source, options = {}, view = "model", schemaVersion = 1) {
      checkSchemaVersion(schemaVersion);
      return inspect(input(source), input(options), input(view), schemaVersion);
    },
    render(source, blockId, options = {}, settings = {}) {
      checkBlockId(blockId);
      return render(input(source), blockId, input(options), input(settings));
    },
    async inspectAsync(source, options = {}, view = "model", schemaVersion = 1) {
      checkSchemaVersion(schemaVersion);
      if (view !== "model" && view !== "ast") throw new TypeError("Expected model or ast");
      return withUrls(source, options, session => session.inspect(input(view), schemaVersion));
    },
    async renderAsync(source, blockId, options = {}, settings = {}) {
      checkBlockId(blockId);
      const encoded = input(settings);
      return withUrls(source, options, session => session.render(blockId, encoded));
    },
  };
}
