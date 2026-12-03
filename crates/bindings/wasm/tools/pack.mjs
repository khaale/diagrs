import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { inspectionTypes } from "./schema-types.mjs";
import { packageLicenses } from "./licenses.mjs";

const binding = fileURLToPath(new URL("../", import.meta.url));
const root = resolve(binding, "../../..");
const target = "wasm32-unknown-unknown";
function cargo(...args) {
  return execFileSync("cargo", args, { cwd: root, encoding: "utf8", maxBuffer: 8 * 1024 * 1024 });
}

const metadata = JSON.parse(cargo("metadata", "--locked", "--format-version", "1", "--filter-platform", target));
const pkg = metadata.packages.find(({ name }) => name === "diagrs-wasm");
const bindgen = process.env.WASM_BINDGEN || "wasm-bindgen";
const requiredVersion = pkg.dependencies.find(({ name }) => name === "wasm-bindgen").req.slice(1);
const installed = execFileSync(bindgen, ["--version"], { encoding: "utf8" }).trim();
if (installed !== `wasm-bindgen ${requiredVersion}`) {
  throw new Error(`Expected wasm-bindgen ${requiredVersion}, got ${installed}`);
}

execFileSync("cargo", ["build", "--locked", "--release", "--target", target, "-p", pkg.name], {
  cwd: root,
  stdio: "inherit",
});

const destination = resolve(process.argv[2] ?? join(metadata.target_directory, "browser-dist"));
mkdirSync(destination, { recursive: true });
const staging = mkdtempSync(join(metadata.target_directory, "diagrs-browser-"));
try {
  const wasm = join(metadata.target_directory, target, "release", "diagrs_wasm.wasm");
  execFileSync(bindgen, ["--target", "web", "--out-dir", staging, "--out-name", "diagrs", "--no-typescript", wasm], {
    stdio: "inherit",
  });
  for (const file of ["index.js", "index.d.ts"]) {
    copyFileSync(join(binding, "web", file), join(staging, file));
  }
  copyFileSync(join(binding, "README.md"), join(staging, "README.md"));
  for (const [version, declarations] of [[1, "inspection.d.ts"], [2, "inspection-v2.d.ts"]]) {
    const file = `inspection-v${version}.schema.json`;
    const schema = join(root, "crates/diagrs/schemas", file);
    copyFileSync(schema, join(staging, file));
    writeFileSync(join(staging, declarations), inspectionTypes(JSON.parse(readFileSync(schema, "utf8"))));
  }
  const manifest = JSON.parse(readFileSync(join(binding, "web/package.json"), "utf8"));
  writeFileSync(join(staging, "package.json"), JSON.stringify({ ...manifest, version: pkg.version }, null, 2));
  packageLicenses(root, staging, metadata, pkg);
  execFileSync("npm", ["pack", "--pack-destination", destination, "--ignore-scripts"], {
    cwd: staging,
    stdio: "inherit",
  });
} finally {
  rmSync(staging, { recursive: true, force: true });
}
