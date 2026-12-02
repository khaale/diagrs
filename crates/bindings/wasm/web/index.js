import init, { inspect, render } from "./diagrs.js";

let ready;

// Copy API records into plain data before encoding, excluding inherited properties and JSON hooks.
function ownData(value) {
  if (value === null || value === undefined || typeof value === "string" ||
      typeof value === "boolean" || Number.isFinite(value)) {
    return value;
  }
  if (Array.isArray(value)) {
    const bytes = Object.setPrototypeOf([], null);
    for (let index = 0; index < value.length; index++) {
      const byte = Object.getOwnPropertyDescriptor(value, index)?.value;
      if (!Number.isInteger(byte) || byte < 0 || byte > 255) {
        throw new TypeError("Expected a dense array of image bytes");
      }
      bytes[index] = byte;
    }
    return bytes;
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

function input(value) {
  if (value === undefined) throw new TypeError("Expected an input value");
  return JSON.stringify(ownData(value));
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
      if (schemaVersion !== 1 && schemaVersion !== 2) {
        throw new RangeError("Unsupported inspection schema version");
      }
      return inspect(input(source), input(options), input(view), schemaVersion);
    },
    render(source, blockId, options = {}, settings = {}) {
      if (!Number.isInteger(blockId) || blockId < 1 || blockId > 0xffffffff) {
        throw new RangeError("Expected a positive 32-bit block id");
      }
      return render(input(source), blockId, input(options), input(settings));
    },
  };
}
