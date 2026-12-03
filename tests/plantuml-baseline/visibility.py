#!/usr/bin/env python3
"""Check visible labels and relative placement using PlantUML 1.2026.2 SVG."""
import argparse
from collections import Counter
import hashlib
from pathlib import Path
import re
import subprocess
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parent
FIXTURES = ROOT.parent / "pipeline-consumer" / "fixtures" / "visibility"
PIN = "7a3eacbccd08311f14b107b1254e179adc1f81fa8bd52bbaf563a37f00ea026f"
SVG = "{http://www.w3.org/2000/svg}"


def blocks(path):
    return re.findall(r"^@startuml.*?^@enduml", path.read_text(), re.M | re.S)


def render(jar, source, rejected=False):
    output = subprocess.run(
        ["java", "-Djava.awt.headless=true", "-jar", str(jar), "-pipe", "-tsvg"],
        input=source.encode(),
        capture_output=True,
        timeout=30,
    )
    assert output.returncode == (200 if rejected else 0), output.stderr.decode()
    return ElementTree.fromstring(output.stdout)


def texts(svg):
    return list(svg.iter(SVG + "text"))


def labels(svg):
    return Counter(t.text for t in texts(svg))


def assert_labels(svg, shown, hidden):
    visible = labels(svg)
    assert all(visible[label] for label in shown), visible
    assert all(not visible[label] for label in hidden), visible


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jar", type=Path, required=True)
    jar = parser.parse_args().jar.resolve()
    assert hashlib.sha256(jar.read_bytes()).hexdigest() == PIN

    for source, (shown, hidden) in zip(
        blocks(FIXTURES / "selectors.puml"),
        [
            (["Visible Service", "Visible Store", "«stable»"], ["Hidden Service", "Unused Service", "«local»"]),
            (["Public Card", "Golden Card", "«api»"], ["Draft Card", "«internal»", "«recorded»"]),
            (["First", "Second", "Other", "«reviewed»", "«linked»", "«pending»", "«scheduled»"], ["«spare»"]),
            (["Compute Box", "Active File", "«runtime»"], ["Unused File", "«binary»"]),
            (["Ready", "Waiting"], ["Ignored", "«signal»"]),
        ],
        strict=True,
    ):
        svg = render(jar, source)
        assert_labels(svg, shown, hidden)
        if "Second" in shown:
            assert labels(svg)["«reviewed»"] == 1

    noted, component_forward, class_forward, qualified, local, bracketed = blocks(FIXTURES / "controls.puml")
    assert_labels(render(jar, noted), ["Attached", "Memo"], ["Unlinked"])
    assert_labels(render(jar, qualified), ["P", "Scoped", "«visible»"], [])
    assert_labels(render(jar, local), ["P", "Scoped", "Outside"], ["«visible»", "«outer»"])
    for rejected in [component_forward, class_forward, bracketed]:
        render(jar, rejected, rejected=True)

    for source, (shown, hidden) in zip(
        blocks(FIXTURES / "methods.puml"),
        [
            (["endpoint : String", "entries : Integer", "«api»", "«storage»"], ["dispatch()", "reconcile()"]),
            (["endpoint : String", "entries : Integer", "«api»", "«storage»", "reconcile()"], ["dispatch()"]),
            (["endpoint : String", "entries : Integer", "«api»", "reconcile()"], ["dispatch()", "«storage»"]),
            (["endpoint : String", "«api»", "service()", "reconcile()"], ["dispatch()", "internal()"]),
            ([], []),
            (["dispatch()"], []),
            (["reconcile()", "connect()", "iterate()", "key : String"], ["dispatch()", "inspect()"]),
        ],
        strict=True,
    ):
        rejected = "hide Gate* methods" in source
        svg = render(jar, source, rejected=rejected)
        if not rejected:
            assert_labels(svg, shown, hidden)

    generated_class, generated_state = blocks(FIXTURES / "generated.puml")
    assert_labels(render(jar, generated_class), ["Card 1", "Anchor", "«generated»"], ["Card 0"])
    assert_labels(render(jar, generated_state), ["S1", "Anchor"], ["S0", "«r0»", "«r1»"])

    (nested,) = blocks(FIXTURES / "nested.puml")
    group = render(jar, nested)
    assert_labels(group, ["Outer Group", "Inner Group", "Entry Card", "Work Card", "Exit Card"], ["Rest Card"])
    ypos = {t.text: float(t.attrib["y"]) for t in texts(group)}
    assert ypos["Work Card"] < ypos["Entry Card"]
    assert ypos["Work Card"] < ypos["Exit Card"]

    sequence, rejected = blocks(FIXTURES / "boxes.puml")
    seq = render(jar, sequence)
    assert_labels(seq, ["First Box", "Caller", "B", "Worker"], ["Unused", "«initiator»", "«worker»"])
    assert all(labels(seq)[label] == 1 for label in ["Caller", "B", "Worker"])
    render(jar, rejected, rejected=True)
    render(jar, rejected.replace("hide A", 'hide "A"'), rejected=True)

    (checkout,) = blocks(ROOT / "cases" / "m7p-use-case" / "input.puml")
    for pragma, directive, axis in [
        ("", "", "y"),
        ("!pragma layout elk", "", "y"),
        ("", "left to right direction", "x"),
        ("!pragma layout elk", "left to right direction", "y"),
    ]:
        source = checkout.replace("@startuml", f"@startuml\n{pragma}\n{directive}")
        svg = render(jar, source)
        coords = {t.text: float(t.attrib[axis]) for t in texts(svg)}
        assert coords["Customer"] < coords["Pay"]
        assert coords["Pay"] < min(coords["Verify card"], coords["Send receipt"])
        assert_labels(svg, ["Checkout system", "«include»", "«extend»"], [])
    nested_checkout = checkout.replace(
        'rectangle "Checkout system"', 'rectangle "Outer system" {\nrectangle "Checkout system"'
    ).replace("CUSTOMER -- PAY", "}\nCUSTOMER -- PAY")
    assert_labels(render(jar, nested_checkout), ["Outer system", "Checkout system", "Pay"], [])
    print("Pinned visibility, Class method rows, grouping, Sequence boxes and checkout placement passed")


if __name__ == "__main__":
    main()
