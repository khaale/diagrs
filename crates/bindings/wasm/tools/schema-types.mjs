// Project the JSON Schema subset used by portable inspection into TS types.
export function inspectionTypes(schema) {
  const version = schema.properties.schema_version.const;
  const suffix = version === 1 ? "" : `V${version}`;
  const name = (key) => key[0].toUpperCase() + key.slice(1) + suffix;
  const document = name("inspectionDocument");
  const view = name("inspectionView");
  const inspection = name("inspection");
  function type(node) {
    if (Object.keys(node).length === 0) return "unknown";
    if (node.$ref) {
      const prefix = "#/$defs/";
      if (!node.$ref.startsWith(prefix) || !schema.$defs[node.$ref.slice(prefix.length)]) {
        throw new Error(`Unknown inspection schema reference: ${node.$ref}`);
      }
      return name(node.$ref.slice(prefix.length));
    }
    if (Object.hasOwn(node, "const")) return JSON.stringify(node.const);
    if (node.enum) return node.enum.map((value) => JSON.stringify(value)).join(" | ");
    if (node.oneOf) return node.oneOf.map(type).join(" | ");
    if (Array.isArray(node.type)) {
      return node.type.map((kind) => type({ ...node, type: kind })).join(" | ");
    }
    switch (node.type) {
      case "integer":
      case "number":
        return "number";
      case "string":
      case "boolean":
      case "null":
        return node.type;
      case "array":
        return `Array<${type(node.items)}>`;
      case "object":
        return "{ " + Object.entries(node.properties).map(([field, value]) => {
          const optional = node.required?.includes(field) ? "" : "?";
          const comment = node === schema.$defs.sourceRange && field !== "source_id"
            ? "/** Half-open UTF-8 byte range endpoint. */ "
            : "";
          return `${comment}${field}${optional}: ${type(value)};`;
        }).join(" ") + " }";
      default:
        throw new Error(`Unsupported inspection schema node: ${JSON.stringify(node)}`);
    }
  }

  return [
    `// Generated from inspection-v${version}.schema.json.`,
    ...Object.entries(schema.$defs).map(([key, value]) => `export type ${name(key)} = ${type(value)};`),
    `type ${document} = ${type(schema)};`,
    `export type ${view} = ${document}["view"];`,
    `export type ${inspection}<V extends ${view} = ${view}> = V extends ${view}`,
    `  ? Omit<${document}, "view" | "blocks"> & {`,
    '      view: V;',
    `      blocks: Array<Omit<${name("block")}, "data"> & {`,
    `        data: V extends "ast" ? ${type(schema.then.properties.blocks.items.properties.data)}`,
    `          : ${type(schema.else.properties.blocks.items.properties.data)};`,
    '      }>;',
    '    }',
    '  : never;',
    '',
  ].join("\n");
}
