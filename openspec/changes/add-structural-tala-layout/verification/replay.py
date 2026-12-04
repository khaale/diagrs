#!/usr/bin/env python3
"""Compare optional TALA, conventional engines and pinned Java on authored sources."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess
import tempfile
import xml.etree.ElementTree as ET


ROOT = Path(__file__).resolve().parents[4]
FIXTURES = ROOT / "tests/pipeline-consumer/fixtures/plantuml-tala"
BASELINE = ROOT / "openspec/changes/evaluate-structural-tala/harness/fixtures"
SELECTOR = re.compile(rb"(?m)^[ \t]*' @diagrs (?:engine|tala) [^\r\n]*\r?\n")


def run(command, source=None, expected=0):
    result = subprocess.run(command, input=source, capture_output=True)
    if expected is not None and result.returncode != expected:
        # Keep fixture text and artifacts out of command diagnostics.
        raise AssertionError(f"{command[1:]} returned {result.returncode}: "
                             f"{result.stderr.decode(errors='replace')}")
    return result


def compare(cli, java, source, name, private=False):
    clean = SELECTOR.sub(b"", source)
    sibling = b"@startuml\n!pragma layout elk\ncomponent Api\ncomponent Worker\nApi --> Worker\n@enduml\n"
    pipe = [cli, "plantuml", "-pipe"]
    grant = ["--diagrs-allow", "bundled_libraries"] if private else []
    separate = []
    for diagram in (source, sibling):
        svg = run([*pipe, *grant, "-tsvg"], diagram).stdout
        ET.fromstring(svg)
        separate.append(svg)
    batch = run([*pipe, *grant, "-tsvg"], source.rstrip() + b"\n" + sibling).stdout
    assert batch == b"".join(separate), name
    assert run([*pipe, *grant, "-tsvg"], source).stdout == separate[0], name
    png = run([*pipe, *grant, "-tpng"], source).stdout
    assert png[:8] == b"\x89PNG\r\n\x1a\n", name
    width, height = struct.unpack(">2I", png[16:24])
    assert width > 0 and height > 0, name
    for fmt in ("-tsvg", "-tpng"):
        command = [*java, "-nometadata", "-pipe", fmt]
        authored = run(command, source).stdout
        plain = run(command, clean).stdout
        if fmt == "-tsvg":
            assert visible_svg(authored) == visible_svg(plain), f"{name}: Java SVG changed"
        else:
            assert authored.startswith(b"\x89PNG"), name
            assert authored == plain, f"{name}: Java PNG changed"
    for engine in ("elk", "graphviz-rust"):
        command = [cli, "render", "--notation", "plantuml", "--engine", engine, "--format", "svg"]
        if private:
            command.append("--allow-bundled-libraries")
        # Give both variants the same input path for source-dependent presentation.
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "control.puml"
            path.write_bytes(source)
            authored = run([*command, path]).stdout
            path.write_bytes(clean)
            plain = run([*command, path]).stdout
            ET.fromstring(authored)
        assert authored == plain, f"{name}: {engine} changed"
        if engine == "elk":
            assert separate[0] != authored, f"{name}: source selector did not change engine"
    print(f"{name}: repeatable TALA SVG, PNG {width} x {height}, ordered batch, Java SVG/PNG and ELK/DOT equality")
    return separate[0]


def visible_svg(svg):
    root = ET.fromstring(svg)
    assert root.tag.endswith("}svg")
    for element in root.iter():
        element.attrib.pop("data-source-line", None)
    return ET.tostring(root)



def check_hints(cli, source, authored):
    command = [cli, "plantuml", "-pipe", "-tsvg"]
    auto = re.sub(rb"(?m)^[ \t]*' @diagrs tala [^\n]*\n", b"", source)
    automatic = run(command, auto).stdout
    assert automatic != authored
    for keyword in (b"near", b"direction", b"position"):
        single = re.sub(rb"(?m)^[ \t]*' @diagrs tala (?!" + keyword + rb" )[^\n]*\n", b"", source)
        svg = run(command, single).stdout
        ET.fromstring(svg)
        state = "changes geometry" if svg != automatic else "same geometry for this fixture"
        print(f"{keyword.decode()}: {state} ({hashlib.sha256(svg).hexdigest()[:12]})")


def check_errors(cli, without, source):
    src = FIXTURES / "local-flow.puml"
    command = [cli, "render", "--notation", "plantuml", "--engine", "tala", "--format", "svg"]
    for name in ("anchor", "member"):
        result = run([*command, BASELINE / f"{name}.puml"], expected=None)
        assert result.returncode and not result.stdout
        assert (b"exact port" if name == "anchor" else b"exact member") in result.stderr
    explicit = run([*command, src]).stdout
    assert explicit == run([cli, "plantuml", "-pipe", "-tsvg"], source).stdout
    capabilities = json.loads(run([without, "capabilities"]).stdout)
    assert all("tala" not in engines for engines in capabilities["layouts"].values())
    result = run([without, "render", "--notation", "plantuml", "--format", "svg", src],
                 expected=None)
    assert result.returncode and not result.stdout and b'MissingEngine' in result.stderr
    assert b'tala' in result.stderr
    run([without, "check", "--notation", "plantuml", src])
    sibling = SELECTOR.sub(b"", source)
    pipe = [without, "plantuml", "-pipe", "-tsvg"]
    single = run(pipe, sibling).stdout
    assert run([cli, "plantuml", "-pipe", "-tsvg"], sibling).stdout == single
    with tempfile.TemporaryDirectory() as temp:
        path = Path(temp) / "mixed.puml"
        path.write_bytes(source + sibling)
        command = [without, "render", "--notation", "plantuml", "--format", "svg"]
        assert run([*command, "--block", "2", path]).stdout == single
    print("Explicit selection, disabled-host diagnostics, typed analysis, sibling selection, and exact-anchor errors")



def check_preprocessing(cli):
    command = [cli, "render", "--notation", "plantuml", "--format", "svg"]
    with tempfile.TemporaryDirectory() as temp:
        path = Path(temp) / "main.puml"
        path.write_text("@startuml\n!pragma layout elk\n!include part.iuml\n@enduml\n")
        include = Path(temp) / "part.iuml"
        body = "package Store {\n  component Repository\n}\n"
        include.write_text("' @diagrs engine tala\n" + body.replace(
            "{\n", "{\n  ' @diagrs tala near missing\n"
        ))
        authored = run([*command, "--allow-local", temp, path]).stdout
        include.write_text(body)
        clean = run([*command, "--allow-local", temp, path]).stdout
        assert authored == clean
        # Conditionals keep the declaration's authored provenance. An
        # active package owns its hint, while a skipped package owns no occurrence.
        for condition, expected in ((1, 3), (0, 0)):
            conditional = (
                "@startuml\n' @diagrs engine tala\ncomponent Controller\n"
                f"!if ({condition})\n"
                "package Data {\n  ' @diagrs tala near missing\n  component Repository\n}\n"
                "!endif\n@enduml\n"
            )
            path.write_text(conditional)
            result = run([*command, "--allow-conditionals", "--allow-functions-and-expressions",
                          "--allow-macros-and-procedures", path], expected=expected)
            if condition:
                at = conditional.index("' @diagrs tala")
                assert f":{at}..".encode() in result.stderr
                assert b"Unknown TALA package target missing" in result.stderr
            else:
                ET.fromstring(result.stdout)
    print("Generated comments remain inert and retained conditional packages own authored hints")



def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True)
    parser.add_argument("--without-tala", type=Path, required=True)
    parser.add_argument("--jar", type=Path, required=True)
    parser.add_argument("--private-spring", type=Path)
    args = parser.parse_args()
    cli = args.cli.resolve()
    without = args.without_tala.resolve()
    java = ["java", "-Djava.awt.headless=true", "-jar", args.jar.resolve()]
    assert b"1.2026.2 / bb8550d" in run([*java, "-version"]).stdout
    source = (FIXTURES / "spring-style.puml").read_bytes()
    authored = compare(cli, java, source, "Public Spring-style graph")
    check_hints(cli, source, authored)
    check_errors(cli, without, (FIXTURES / "local-flow.puml").read_bytes())
    check_preprocessing(cli)
    if args.private_spring:
        compare(cli, java, args.private_spring.read_bytes(), "Private Spring Boot graph", private=True)


if __name__ == "__main__":
    main()
