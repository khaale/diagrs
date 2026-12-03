#!/usr/bin/env python3
"""Check State description compartments and transition directions in pinned Java SVGs."""
import argparse
import hashlib
import json
from pathlib import Path

from visibility import FIXTURES, PIN, ROOT, SVG, blocks, render, texts


def has_divider(svg, label):
    # The compact empty state has a bare rectangle and title. Java groups
    # a state with a description compartment and draws its divider as a line.
    return any(
        group.get("class") == "entity"
        and any(text.text == label for text in group.findall(SVG + "text"))
        and group.find(SVG + "line") is not None
        for group in svg.iter(SVG + "g")
    )


def check_compartments(jar):
    source = (FIXTURES.parent / "classic-layout" / "state-compartments.puml").read_text()
    for engine in ("", "!pragma layout elk\n"):
        for directive in ("", "show empty description\n", "hide empty description\n"):
            diagram = source.replace("@startuml\n", "@startuml\n" + engine + directive, 1)
            svg = render(jar, diagram)
            label_map = {text.text: text for text in texts(svg)}
            for name in ("Explicit", "Implicit", "Child", "Nested"):
                assert name in label_map
                assert has_divider(svg, name) == (not directive.startswith("hide")), name
            assert has_divider(svg, "Populated")
            assert float(label_map["duty: calibrate"].get("y")) < float(
                label_map["archive receipt"].get("y")
            )
            # Java draws compound headers outside the simple-entity groups.
            for name in ("Enclosure", "Annotated"):
                parent = next(g for g in svg.iter(SVG + "g") if label_map[name] in list(g))
                children = list(parent)
                previous = children[children.index(label_map[name]) - 1]
                assert previous.tag == SVG + "line"
                assert previous.get("y1") == previous.get("y2")
            # The pinned ELK backend omits the authored compound description.
            assert ("observe pressure" in label_map) == (not engine)
            transitions = {"begin", "arrive", "confirm", "process", "transfer", "observe", "finish"}
            assert transitions <= label_map.keys()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jar", type=Path, required=True)
    jar = parser.parse_args().jar.resolve()
    assert hashlib.sha256(jar.read_bytes()).hexdigest() == PIN
    case = ROOT / "cases" / "state-residual"
    expected = json.loads((case / "expected.json").read_text())["blocks"]
    for source, expectation in zip(blocks(case / "input.puml"), expected, strict=True):
        if expectation["java"]["status"] == "rejected":
            render(jar, source, rejected=True)
            continue
        svg = render(jar, source)
        view = expectation["facts"]["view"]
        labels = {text.text: text for text in texts(svg)}
        assert set(labels) == set(view["labels"]), labels.keys()
        if "intake: check seal" in labels:
            assert [text.text for text in texts(svg)] == view["labels"]
            assert has_divider(svg, "Dépôt")
        if "axis" in view:
            axis = "x" if view["axis"] == "left" else "y"
            start = float(labels["Source"].attrib[axis])
            end = float(labels["Target"].attrib[axis])
            assert (end > start if view["axis"] == "down" else end < start), (axis, start, end)
            assert len(list(svg.iter(SVG + "polygon"))) == 1
        if "empty_divider" in view:
            assert has_divider(svg, "Vacant") == view["empty_divider"]
            assert has_divider(svg, "Filled")
            assert len(list(svg.iter(SVG + "polygon"))) == 1
    check_compartments(jar)
    print("Pinned Java State description, direction, visibility, compartment and sibling controls passed")


if __name__ == "__main__":
    main()
