#!/usr/bin/env python3
"""Check State description compartments and transition directions in pinned Java SVGs."""
import argparse
import hashlib
import json
from pathlib import Path

from visibility import PIN, ROOT, SVG, blocks, render, texts


def has_divider(svg, label):
    # The compact empty state has a bare rectangle and title. Java groups
    # a state with a description compartment and draws its divider as a line.
    return any(
        any(text.text == label for text in group.findall(SVG + "text"))
        and group.find(SVG + "line") is not None
        for group in svg.iter(SVG + "g")
    )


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
    print("Pinned Java State description, direction, visibility and sibling controls passed")


if __name__ == "__main__":
    main()
