"""Bundle all three native commands from a completed Cargo release build."""

import argparse
from pathlib import Path
import subprocess
import tarfile
import zipfile


ROOT = Path(__file__).resolve().parents[1]


def package(target, smoke=False):
    windows = target.endswith("-windows-msvc")
    suffix = ".exe" if windows else ""
    build = ROOT / "target" / target / "release"
    name = f"diagrs-{target}"
    bundle = {}
    for command in ("diagrs", "plantuml", "mmdc"):
        binary = build / f"{command}{suffix}"
        if smoke:
            subprocess.run([binary, "--version"], check=True)
        bundle[f"bin/{binary.name}"] = binary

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
    parser.add_argument("--smoke", action="store_true", help="Run each binary before archiving")
    args = parser.parse_args()
    print(package(args.target, smoke=args.smoke), flush=True)
