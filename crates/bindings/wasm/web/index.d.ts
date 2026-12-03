import type { Diagnostic, Inspection, InspectionView, SourceRange } from "./inspection.js";

import type { InspectionV2 } from "./inspection-v2.js";

export type * from "./inspection.js";
export type * from "./inspection-v2.js";

export interface Source {
  /** A canonical relative virtual path. The <stdlib> root is reserved. */
  id: string;
  text: string;
}

export interface Permissions {
  localFiles?: boolean;
  bundledLibraries?: boolean;
  urls?: boolean;
  macrosAndProcedures?: boolean;
  functionsAndExpressions?: boolean;
  conditionals?: boolean;
  loops?: boolean;
}

export interface InputOptions {
  /** In-memory PNG, JPEG, GIF or supported self-contained SVG snapshots by canonical virtual path. */
  images?: Record<string, number[]>;
  /** Every grant defaults to false. */
  permissions?: Permissions;
  limits?: {
    maxDepth?: number;
    maxOperations?: number;
    maxOutputBytes?: number;
  };
  /** Text snapshots keyed by canonical virtual paths outside <stdlib>. */
  files?: Record<string, string>;
}

export interface NetworkInputOptions extends InputOptions {
  /** Exact HTTP(S) origins for this call. Requires permissions.urls to perform a fetch. */
  urlOrigins?: readonly string[];
}

export type Engine = "elk" | "graphviz-rust" | "sequence" | "activity" | "timing" | "outline";
export type Format = "svg" | "png";

export interface Capabilities {
  notation: "plantuml";
  inspection_schema_version: 1;
  inspection_schema_versions: [1, 2];
  families: (
    | { family: "diagrs.structural"; diagram: "component"; engines: ["elk", "graphviz-rust"] }
    | { family: "diagrs.sequence"; diagram: "sequence"; engines: "sequence"[] }
    | { family: "diagrs.activity"; diagram: "activity"; engines: "activity"[] }
    | { family: "diagrs.state"; diagram: "state"; engines: ["elk"] }
    | { family: "diagrs.timing"; diagram: "timing"; engines: ["timing"] }
    | { family: "diagrs.structural.class"; diagram: "class"; engines: ["elk", "graphviz-rust"] }
    | { family: "diagrs.structural.object"; diagram: "object"; engines: ["elk", "graphviz-rust"] }
    | { family: "diagrs.structural.use-case"; diagram: "use_case"; engines: ["elk", "graphviz-rust"] }
    | { family: "diagrs.structural.deployment"; diagram: "deployment"; engines: ["elk", "graphviz-rust"] }
    | { family: "diagrs.files"; diagram: "files"; engines: "outline"[] }
    | { family: "diagrs.structured-data"; diagram: "json"; engines: "outline"[] }
  )[];
  formats: Format[];
}

export interface RenderSettings {
  format?: Format;
  engine?: Engine;
  nodeSpacing?: number;
  rankSpacing?: number;
}

export interface RenderIssue {
  kind: "layout_warning" | "missing_presenter" | "incompatible_family" | "missing_engine" | "view" | "layout" | "export";
  message: string;
  source: SourceRange | null;
}

export type RenderedArtifact =
  | { format: "svg"; text: string }
  | { format: "png"; bytes: Uint8Array };

export type RenderResult = {
  block_id: number;
  completeness: "complete" | "partial";
  document_diagnostics: Diagnostic[];
  diagnostics: Diagnostic[];
} & (
  | { status: "rendered"; engine: Engine; artifact: RenderedArtifact; warnings: RenderIssue[] }
  | { status: "unavailable"; error: RenderIssue }
);

type VersionedInspection<V extends InspectionView, S extends 1 | 2> =
  S extends 1 ? Inspection<V> : InspectionV2<V>;

export interface BrowserApplication {
  capabilities(): Capabilities;
  inspect(source: Source, options?: InputOptions, view?: undefined, schemaVersion?: 1): Inspection<"model">;
  inspect<V extends InspectionView>(source: Source, options: InputOptions | undefined, view: V, schemaVersion?: 1): Inspection<V>;
  inspect<V extends InspectionView | undefined, S extends 1 | 2>(
    source: Source, options: InputOptions | undefined, view: V, schemaVersion: S,
  ): VersionedInspection<V extends InspectionView ? V : "model", S>;
  inspectAsync(source: Source, options?: NetworkInputOptions, view?: undefined, schemaVersion?: 1): Promise<Inspection<"model">>;
  inspectAsync<V extends InspectionView>(source: Source, options: NetworkInputOptions | undefined, view: V, schemaVersion?: 1): Promise<Inspection<V>>;
  inspectAsync<V extends InspectionView | undefined, S extends 1 | 2>(
    source: Source, options: NetworkInputOptions | undefined, view: V, schemaVersion: S,
  ): Promise<VersionedInspection<V extends InspectionView ? V : "model", S>>;
  renderAsync(source: Source, blockId: number, options?: NetworkInputOptions, settings?: RenderSettings): Promise<RenderResult>;
  /** Uses the 1-based id returned by inspect for the same source and input options. */
  render(source: Source, blockId: number, options?: InputOptions, settings?: RenderSettings): RenderResult;
}

/** The first successful initialization of this module determines the WASM asset. */
export function initialize(module?: URL | string | BufferSource): Promise<BrowserApplication>;
