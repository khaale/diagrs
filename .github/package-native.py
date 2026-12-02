"""Bundle the native executable and CLI wrappers from a Cargo release build."""

import argparse
import json
from pathlib import Path
import subprocess
import tarfile
from tempfile import TemporaryDirectory
import zipfile


ROOT = Path(__file__).resolve().parents[1]


def graphviz_notices(target, directory):
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1",
         "--filter-platform", target], cwd=ROOT,
    ))
    packages = {pkg["id"]: pkg for pkg in metadata["packages"]}
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    pending = [next(pkg["id"] for pkg in packages.values() if pkg["name"] == "graphviz-pure")]
    visited = set()
    files = {}
    notices = []
    prefix = "share/diagrs/licenses"
    while pending:
        pkg_id = pending.pop()
        if pkg_id in visited:
            continue
        visited.add(pkg_id)
        pkg = packages[pkg_id]
        name, version = pkg["name"], pkg["version"]
        label = f"{name}-{version}"
        source = Path(pkg["manifest_path"]).parent
        def notice_file(file):
            return file.is_file() and file.name.lower().startswith(
                ("license", "licence", "notice", "copying", "copyright")
            )
        notices_for_crate = [file for file in source.iterdir() if notice_file(file)]
        if pkg["license_file"]:
            notices_for_crate.append(source / pkg["license_file"])
        notices_for_crate.extend(file for file in (source / "LICENSES").glob("**/*") if file.is_file())
        if not notices_for_crate:
            raise RuntimeError(f"Missing notice files for {label}")
        for file in notices_for_crate:
            files[f"{prefix}/{label}/{file.relative_to(source)}"] = file
        notices.append(f"{label}: {pkg['license']} (https://crates.io/crates/{name}/{version})")
        pending.extend(dep["pkg"] for dep in nodes[pkg_id]["deps"]
                       if any(kind["kind"] is None for kind in dep["dep_kinds"]))
    index = directory / "graphviz-source.txt"
    index.write_text("\n".join(sorted(notices)) + "\n", encoding="utf-8")
    files[f"{prefix}/{index.name}"] = index
    return files


def package(target, smoke=False):
    windows = target.endswith("-windows-msvc")
    suffix = ".exe" if windows else ""
    build = ROOT / "target" / target / "release"
    name = f"diagrs-{target}"
    binary = build / f"diagrs{suffix}"
    if smoke:
        for arguments in (("--version",), ("plantuml", "--version"), ("mmdc", "--version")):
            subprocess.run([binary, *arguments], check=True)

    bundle = {f"bin/{binary.name}": binary}
    bundle["README.md"] = ROOT / "README.md"
    for app in ("diagrs-cli", "plantuml-cli", "mermaid-cli"):
        bundle[f"share/diagrs/{app}.md"] = ROOT / "crates/apps" / app / "README.md"
    for schema in sorted((ROOT / "crates/diagrs/schemas").glob("inspection-v*.schema.json")):
        bundle[f"share/diagrs/{schema.name}"] = schema

    assets = ROOT / "crates"
    for directory, files in (
        ("apps/diagrs-cli/assets", ("OFL.txt", "C4-PlantUML-LICENSE.txt")),
        ("notations/plantuml/stdlib/themes", ("LICENSE", "CERULEAN-LICENSE", "README.md")),
        ("notations/plantuml/assets/creole", ("Open-Iconic-LICENSE.txt", "README.md")),
    ):
        for filename in files:
            bundle[f"share/diagrs/licenses/{Path(directory).name}/{filename}"] = (
                assets / directory / filename
            )
    for filename in ("LICENSE", "LICENSE-APACHE", "LICENSE-MIT", "NOTICE"):
        if (ROOT / filename).is_file():
            bundle[filename] = ROOT / filename

    output = ROOT / "target/dist"
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory() as temporary:
        bundle.update(graphviz_notices(target, Path(temporary)))
        for mode in ("plantuml", "mmdc"):
            wrapper = Path(temporary) / (f"{mode}.cmd" if windows else mode)
            if windows:
                wrapper.write_bytes(f'@echo off\r\n"%~dp0diagrs.exe" {mode} %*\r\n'.encode("ascii"))
            else:
                wrapper.write_text(
                    '#!/bin/sh\n'
                    'script=$0\n'
                    'case "$script" in */*) ;; *) script=$(command -v "$script") || exit 127 ;; esac\n'
                    f'exec "${{script%/*}}/diagrs" {mode} "$@"\n',
                    encoding="ascii",
                )
                wrapper.chmod(0o755)
            bundle[f"bin/{wrapper.name}"] = wrapper

        if windows:
            path = output / f"{name}.zip"
            with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED) as archive:
                for entry, source in bundle.items():
                    archive.write(source, f"{name}/{entry}")
        else:
            path = output / f"{name}.tar.gz"
            with tarfile.open(path, "w:gz") as archive:
                for entry, source in bundle.items():
                    archive.add(source, arcname=f"{name}/{entry}")
    return path


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", help="Native Rust target triple")
    parser.add_argument("--smoke", action="store_true", help="Run all three CLI modes before archiving")
    args = parser.parse_args()
    print(package(args.target, smoke=args.smoke), flush=True)
