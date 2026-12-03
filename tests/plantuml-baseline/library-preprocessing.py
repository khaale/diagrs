"""Compare visible facts for authored preprocessing fixtures with pinned Java."""

import argparse
import hashlib
from pathlib import Path
import subprocess
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "tests/pipeline-consumer/fixtures/library-preprocessing"
C4_EVIDENCE = ROOT / "openspec/changes/complete-plantuml-themes-and-stdlib/evidence"
PIN = "7a3eacbccd08311f14b107b1254e179adc1f81fa8bd52bbaf563a37f00ea026f"
PIPE = ["-pipe", "-tsvg", "-charset", "UTF-8", "-nometadata"]
SVG = "{http://www.w3.org/2000/svg}"
MACROS = "macros_and_procedures"
EXPRESSIONS = "functions_and_expressions"
CONDITIONALS = "conditionals"
LOCAL = "local_files"
LOOPS = "loops"
C4_GRANTS = ["bundled_libraries", MACROS, EXPRESSIONS, CONDITIONALS, LOOPS]
C4_TAGS = "«verified» «internal» «person»"

# Reviewed from the authored diagrams. Check the same facts in each renderer.
CASES = {
    "literal": ([MACROS], ["Intake", "Storage", "feeds"]),
    "parameterized": ([MACROS], ["Dispatch, desk", "Archive", "forwards"]),
    "definition-guards": ([MACROS, CONDITIONALS], ["Open", "Reset"]),
    "library": ([LOCAL, MACROS, EXPRESSIONS], ["Relay", "Depot", "via courier"]),
    "named-macro-only": ([MACROS], ["Arrival, north", "Relay", "dispatches", "continues"]),
    "control": ([LOCAL, EXPRESSIONS, CONDITIONALS, LOOPS], ["Hub", "West", "East"]),
    "foreach-scope": ([EXPRESSIONS, CONDITIONALS, LOOPS], ["West station 1 -2 East"]),
    "theme-capture": ([LOCAL, MACROS, EXPRESSIONS, CONDITIONALS], ["Example"]),
    "c4-arguments": (
        C4_GRANTS,
        ["Reader", "Reads, writes", "Gateway API", "Receives calls", "[Rust]", "calls, reads", "[HTTPS]"],
    ),
    "c4-named": (
        C4_GRANTS,
        ["«person»", "Site visitor", "«container»", "Checkout API", "[Rust]", "places order"],
    ),
    "c4-tag-order": (
        C4_GRANTS,
        [C4_TAGS, "Reader", "Reads, writes", "Gateway API", "[Rust]", "calls, reads", "[HTTPS]", "Next"],
    ),
}


def render(command, case, directory=FIXTURES):
    return subprocess.run(
        command, input=(directory / f"{case}.puml").read_bytes(),
        cwd=directory, capture_output=True, timeout=60,
    )


def native_command(cli, grants):
    return [str(cli), "plantuml", *PIPE, *(item for grant in grants for item in ("--diagrs-allow", grant))]


def check_image(process, renderer, case, labels):
    process.check_returncode()
    svg = ElementTree.fromstring(process.stdout)
    assert svg.tag == f"{SVG}svg" and len(svg), (renderer, case, "empty image")
    kind = "text" if renderer == "java" else "title"
    text = " ".join(" ".join("".join(item.itertext()) for item in svg.iter(SVG + kind)).split())
    for label in labels:
        assert label in text, (renderer, case, label, text)
    if case == "c4-tag-order":
        fills = {item.get("fill", "").lower() for item in svg.iter()}
        assert {"#08427b", "#438dd5"} <= fills, (renderer, case, fills)
    if case == "definition-guards":
        assert "Closed" not in text, (renderer, case, text)
    if case == "theme-capture":
        fills = {item.get("fill", "").lower() for item in svg.iter()}
        assert "#eaf2f8" in fills and "#ddeeaa" not in fills, (renderer, case, fills)
    if case == "control":
        component_fills = [
            box.get("fill", "").lower() for box in svg.iter(SVG + "rect")
            if float(box.get("width", "0")) >= 30 and float(box.get("height", "0")) >= 18
        ]
        assert component_fills.count("#cceeff") == 3, (renderer, case, component_fills)
        assert not any(item.get("fill", "").lower() == "#ff0000" for item in svg.iter())


def check_c4_property_table(java, output):
    case = "c4-property-table"
    process = render(java, case, C4_EVIDENCE)
    process.check_returncode()
    svg = ElementTree.fromstring(process.stdout)
    entities = {
        group.get("data-qualified-name"): [label.text for label in group.iter(SVG + "text")]
        for group in svg.iter(SVG + "g") if group.get("class") == "entity"
    }
    cells = ["Region", "North", "Owner", "Platform", "Primary"]
    assert entities["U"][:3] == C4_TAGS.split()
    assert [label for label in entities["U"] if label in cells] == cells
    for alias in ("Api", "Next"):
        assert not set(cells).intersection(entities[alias])
    if output:
        (output / f"{case}.java.svg").write_bytes(process.stdout)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jar", type=Path, required=True)
    parser.add_argument("--diagrs", type=Path, required=True)
    parser.add_argument("--out", type=Path, help="optionally save the paired synthetic SVGs")
    args = parser.parse_args()
    jar = args.jar.resolve()
    cli = args.diagrs.resolve()
    if hashlib.sha256(jar.read_bytes()).hexdigest() != PIN:
        parser.error("PlantUML 1.2026.2 JAR checksum mismatch")
    if args.out:
        args.out.mkdir(parents=True, exist_ok=True)
    java = [
        "java", "-Djava.awt.headless=true", "-DPLANTUML_SECURITY_PROFILE=ALLOWLIST",
        f"-Dplantuml.allowlist.path={FIXTURES}", "-jar", str(jar), *PIPE,
    ]
    for case, (grants, labels) in CASES.items():
        for renderer, cmd in (("java", java), ("diagrs", native_command(cli, grants))):
            process = render(cmd, case)
            check_image(process, renderer, case, labels)
            if args.out:
                (args.out / f"{case}.{renderer}.svg").write_bytes(process.stdout)
    for case in ("literal", "parameterized"):
        denied = render(native_command(cli, []), case)
        assert denied.returncode == 200 and not denied.stdout, (case, denied.returncode)
        assert b":2: PlantUML input permission denied: macros_and_procedures" in denied.stderr
    check_c4_property_table(java, args.out)
    print(f"Verified {len(CASES)} Java/diagrs SVG pairs, both default macro denials and the Java C4 property table.")


if __name__ == "__main__":
    main()
