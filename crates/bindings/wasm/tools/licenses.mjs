import { execFileSync } from "node:child_process";
import { copyFileSync, cpSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";

export function packageLicenses(root, staging, metadata, binding) {
  const directory = join(staging, "licenses");
  mkdirSync(directory);
  copyFileSync(join(root, "tests/pipeline-consumer/fixtures/m3/font/OFL.txt"), join(directory, "Golos-Text-OFL.txt"));
  copyFileSync(join(root, "crates/notations/plantuml/stdlib/c4/LICENSE"), join(directory, "C4-PlantUML-MIT.txt"));

  const creole = join(root, "crates/notations/plantuml/assets/creole");
  const artwork = join(directory, "plantuml-creole");
  mkdirSync(artwork);
  for (const file of ["README.md", "Open-Iconic-LICENSE.txt"]) {
    copyFileSync(join(creole, file), join(artwork, file));
  }

  const themes = join(root, "crates/notations/plantuml/stdlib/themes");
  const toy = join(directory, "plantuml-toy");
  mkdirSync(toy);
  copyFileSync(join(themes, "LICENSE"), join(toy, "LICENSE"));
  copyFileSync(join(themes, "README.md"), join(toy, "README.md"));
  copyFileSync(join(themes, "CERULEAN-LICENSE"), join(toy, "CERULEAN-LICENSE"));

  const sysroot = execFileSync("rustc", ["--print", "sysroot"], { cwd: root, encoding: "utf8" }).trim();
  const rustDocs = join(sysroot, "share/doc/rust");
  const rust = join(directory, "rust");
  cpSync(join(rustDocs, "licenses"), rust, { recursive: true });
  copyFileSync(join(rustDocs, "COPYRIGHT-library.html"), join(rust, "COPYRIGHT-library.html"));

  const packages = new Map(metadata.packages.map((pkg) => [pkg.id, pkg]));
  const nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
  const runtime = new Set();
  function visit(id) {
    if (runtime.has(id) || packages.get(id).targets.some(({ kind }) => kind.includes("proc-macro"))) {
      return;
    }
    runtime.add(id);
    for (const dep of nodes.get(id).deps) {
      if (dep.dep_kinds.some(({ kind }) => kind === null)) visit(dep.pkg);
    }
  }
  visit(binding.id);

  const notices = [];
  for (const id of [...runtime].sort()) {
    const pkg = packages.get(id);
    if (!pkg.source) continue;
    const label = `${pkg.name}-${pkg.version}`;
    const source = dirname(pkg.manifest_path);
    const files = readdirSync(source, { withFileTypes: true })
      .filter((entry) => entry.isFile() && /^(licen[cs]e|copying|notice|copyright)/i.test(entry.name))
      .map((entry) => join(source, entry.name));
    if (pkg.license_file) files.push(resolve(source, pkg.license_file));
    // These crates omit the workspace license from their crates.io archives.
    // The local copy comes from Nugine/simd at d74c030d9dc4f3cae02146d1f497ff62726ef09a.
    if (!files.length && ["uuid-simd-0.8.0", "vsimd-0.8.0"].includes(label)) {
      files.push(join(root, "crates/bindings/wasm/licenses/Nugine-simd-MIT.txt"));
    }
    if (!files.length) throw new Error(`Missing notice files for ${label}`);
    const dest = join(directory, label);
    mkdirSync(dest);
    for (const file of new Set(files)) copyFileSync(file, join(dest, basename(file)));
    if (readdirSync(source, { withFileTypes: true })
      .some((entry) => entry.isDirectory() && entry.name === "LICENSES")) {
      cpSync(join(source, "LICENSES"), join(dest, "LICENSES"), { recursive: true });
    }
    notices.push(`${label}: ${pkg.license ?? pkg.license_file} (https://crates.io/crates/${pkg.name}/${pkg.version})`);
  }
  writeFileSync(join(directory, "dependencies.txt"), notices.join("\n") + "\n");
}
