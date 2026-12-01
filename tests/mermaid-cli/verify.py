#!/usr/bin/env python3
"""Compare the pinned npm mmdc and the bundled mmdc as subprocesses."""

import argparse
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import tempfile
import xml.etree.ElementTree as ET

HERE = Path(__file__).resolve().parent
FRONTEND_FIXTURES = HERE.parent / "mermaid-consumer" / "fixtures"
SVG = "{http://www.w3.org/2000/svg}"
PROGRESS = "Generating single mermaid chart\n"
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"


def invoke(bin_dir, cwd, command, *args):
    env = dict(os.environ, PATH=str(bin_dir) + os.pathsep + os.environ["PATH"], NO_COLOR="1")
    assert shutil.which(command, path=env["PATH"]) == str(bin_dir / command)
    return subprocess.run(
        [command, *args], cwd=cwd, env=env, stdin=subprocess.DEVNULL,
        capture_output=True, encoding="utf-8", timeout=60, check=False,
    )


def expect(result, status, stdout, diagnostic=None):
    assert (result.returncode, result.stdout) == (status, stdout), result
    if diagnostic is None:
        assert result.stderr == "", result
    else:
        assert diagnostic in result.stderr, result


def svg_labels(path, upstream):
    root = ET.parse(path).getroot()
    assert root.tag == SVG + "svg", path
    if upstream:
        return {"".join(node.itertext()).strip() for node in root.iter(SVG + "text")}
    return {
        label.text for group in root.iter(SVG + "g")
        if group.find(SVG + "path") is not None
        for label in group.findall(SVG + "title")
    }


def render(bin_dir, consumer, source, output):
    return invoke(bin_dir, consumer, "mmdc", "-i", source, "-o", output)


def verify(bin_dir, upstream):
    with tempfile.TemporaryDirectory(prefix="mmdc-consumer-") as directory:
        consumer = Path(directory)
        (consumer / "out dir").mkdir()
        for fixture in ("message.mmd", "alternatives.mmd", "unsupported.mmd"):
            shutil.copyfile(FRONTEND_FIXTURES / fixture, consumer / fixture)
        shutil.copyfile(HERE / "fixtures" / "invalid.mmd", consumer / "invalid.mmd")

        if upstream:
            expect(invoke(bin_dir, consumer, "mmdc", "--version"), 0, "11.12.0\n")
        else:
            for command in ("mmdc", "diagrs", "plantuml"):
                result = invoke(bin_dir, consumer, command, "--version")
                assert result.returncode == 0 and result.stdout and not result.stderr, result
                print(f"Co-installed {command}: {result.stdout.splitlines()[0]}")

        result = render(bin_dir, consumer, "message.mmd", "output.svg")
        expect(result, 0, PROGRESS)
        output = consumer / "output.svg"
        assert {"Client", "Billing", "pay"} <= svg_labels(output, upstream)
        if os.name == "posix":
            assert stat.S_IMODE(output.stat().st_mode) == 0o640

        destination = "out dir/sequence output.svg"
        result = render(bin_dir, consumer, "alternatives.mmd", destination)
        expect(result, 0, PROGRESS)
        labels = svg_labels(consumer / destination, upstream)
        assert {"Client", "Billing API", "find", "found", "create", "[пусто]"} <= labels
        assert "[найдено]" in labels
        if not upstream:
            assert "alt" in labels

        result = render(bin_dir, consumer, "invalid.mmd", "invalid.svg")
        expect(result, 1, PROGRESS, "Parse error" if upstream else "invalid.mmd:2:")
        assert not (consumer / "invalid.svg").exists()

        result = render(bin_dir, consumer, "message.mmd", "output.txt")
        expect(result, 1, "", "Output file must end with")
        assert not (consumer / "output.txt").exists()

        result = render(bin_dir, consumer, "message.mmd", "output.png")
        if upstream:
            expect(result, 0, PROGRESS)
            assert (consumer / "output.png").read_bytes().startswith(PNG_SIGNATURE)
        else:
            expect(result, 1, "", 'Output file must end with ".svg"')
            assert not (consumer / "output.png").exists()

        result = render(bin_dir, consumer, "unsupported.mmd", "opt.svg")
        if upstream:
            expect(result, 0, PROGRESS)
            assert {"opt", "Invented", "Ghost", "invisible"} <= svg_labels(consumer / "opt.svg", True)
        else:
            expect(result, 1, PROGRESS, "unsupported.mmd:4:")
            assert not (consumer / "opt.svg").exists()

        original = output.read_bytes()
        result = render(bin_dir, consumer, "invalid.mmd", "output.svg")
        expect(result, 1, PROGRESS, "Parse error" if upstream else "invalid.mmd:2:")
        assert output.read_bytes() == original

        if os.name == "posix":
            output.chmod(0o664)
        result = render(bin_dir, consumer, "alternatives.mmd", "output.svg")
        expect(result, 0, PROGRESS)
        assert svg_labels(output, upstream) == labels
        if os.name == "posix":
            assert stat.S_IMODE(output.stat().st_mode) == 0o664
        assert {file.name for file in consumer.iterdir()} == (
            {"message.mmd", "alternatives.mmd", "invalid.mmd", "unsupported.mmd",
             "output.svg", "out dir"} | ({"output.png", "opt.svg"} if upstream else set())
        )
        print(f"{'Upstream' if upstream else 'Shim'}: process and artifact checks passed")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--oracle", type=Path, required=True, help="npm install prefix")
    parser.add_argument("--install", type=Path, required=True, help="unpacked diagrs archive root")
    args = parser.parse_args()
    modules = args.oracle.resolve() / "node_modules"
    for package, version in (
        ("@mermaid-js/mermaid-cli", "11.12.0"), ("mermaid", "11.12.0"), ("puppeteer", "23.11.1"),
    ):
        metadata = json.loads((modules / package / "package.json").read_text(encoding="utf-8"))
        assert (metadata["name"], metadata["version"]) == (package, version), metadata
    if os.name == "posix":
        os.umask(0o027)
    verify(modules / ".bin", upstream=True)
    verify(args.install.resolve() / "bin", upstream=False)


if __name__ == "__main__":
    main()
