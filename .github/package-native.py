"""Bundle the native executable and CLI wrappers from a Cargo release build."""

import argparse
import json
from pathlib import Path
import subprocess
import tarfile
from tempfile import TemporaryDirectory
import zipfile


ROOT = Path(__file__).resolve().parents[1]


def dependency_notices(target, directory, tala):
    command = ["cargo", "metadata", "--locked", "--format-version", "1",
               "--filter-platform", target]
    if tala:
        command += ["--features", "diagrs-cli/tala"]
    metadata = json.loads(subprocess.check_output(command, cwd=ROOT))
    packages = {pkg["id"]: pkg for pkg in metadata["packages"]}
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    package_ids = {pkg["name"]: pkg["id"] for pkg in packages.values()
                   if pkg["name"] in ("graphviz-pure", "d2-rs-tala")}
    roots = {"graphviz": package_ids["graphviz-pure"]}
    if tala:
        roots["tala"] = package_ids["d2-rs-tala"]
    files = {}
    prefix = "share/diagrs/licenses"
    for engine, pkg_id in roots.items():
        pending = [pkg_id]
        visited = set()
        notices = []
        while pending:
            pkg_id = pending.pop()
            if pkg_id in visited:
                continue
            visited.add(pkg_id)
            pkg = packages[pkg_id]
            name, version = pkg["name"], pkg["version"]
            label = f"{name}-{version}"
            source = Path(pkg["manifest_path"]).parent
            if (pkg["source"] or "").startswith("git+"):
                url, revision = pkg["source"].removeprefix("git+").rsplit("#", 1)
                url = url.split("?", 1)[0].removesuffix(".git")
                checkout = source.parents[1]
                for filename in ("LICENSE", "THIRD_PARTY_NOTICES.md"):
                    file = checkout / filename
                    if not file.is_file():
                        raise RuntimeError(f"Missing notice file for {label}: {file}")
                    files[f"{prefix}/d2-rs/{filename}"] = file
                source_url = f"{url}/tree/{revision}"
            else:
                def notice_file(file):
                    return file.is_file() and file.name.lower().startswith(
                        ("license", "licence", "notice", "copying", "copyright")
                    )
                notices_for_crate = [file for file in source.iterdir() if notice_file(file)]
                if pkg["license_file"]:
                    notices_for_crate.append(source / pkg["license_file"])
                notices_for_crate.extend(file for file in (source / "LICENSES").glob("**/*")
                                         if file.is_file())
                if not notices_for_crate:
                    raise RuntimeError(f"Missing notice files for {label}")
                for file in notices_for_crate:
                    files[f"{prefix}/{label}/{file.relative_to(source)}"] = file
                source_url = f"https://crates.io/crates/{name}/{version}"
            notices.append(f"{label}: {pkg['license']} ({source_url})")
            pending.extend(dep["pkg"] for dep in nodes[pkg_id]["deps"]
                           if any(kind["kind"] is None for kind in dep["dep_kinds"]))
        index = directory / f"{engine}-source.txt"
        header = "TALA and D2 Core source is available under MPL-2.0 at the revision below.\n\n" if engine == "tala" else ""
        index.write_text(header + "\n".join(sorted(notices)) + "\n", encoding="utf-8")
        files[f"{prefix}/{index.name}"] = index
    return files


def package(target, smoke=False, tala=False):
    windows = target.endswith("-windows-msvc")
    suffix = ".exe" if windows else ""
    build = ROOT / "target" / target / "release"
    name = f"diagrs-{target}" + ("-tala" if tala else "")
    binary = build / f"diagrs{suffix}"
    if smoke:
        for arguments in (("--version",), ("plantuml", "--version"), ("mmdc", "--version")):
            subprocess.run([binary, *arguments], check=True)
        capabilities = json.loads(subprocess.check_output([binary, "capabilities"]))
        if ("tala" in capabilities["layouts"]["diagrs.structural"]) != tala:
            raise RuntimeError("The binary and packaging options disagree about TALA support")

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
        bundle.update(dependency_notices(target, Path(temporary), tala))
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
    parser.add_argument("--tala", action="store_true", help="Bundle a TALA-enabled build and its licenses")
    args = parser.parse_args()
    print(package(args.target, smoke=args.smoke, tala=args.tala), flush=True)
