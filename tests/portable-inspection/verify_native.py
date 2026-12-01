"""Exercise a built or installed diagrs executable as a separate process."""

import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
from xml.etree import ElementTree

from jsonschema import Draft202012Validator
from PIL import Image

FIXTURES = Path(__file__).resolve().parent
SCHEMA = FIXTURES.parents[1] / "crates/diagrs/schemas/inspection-v1.schema.json"
INPUT = ["--notation", "plantuml"]
MIXED = (FIXTURES / "mixed.puml").read_bytes()
PARTIAL = (FIXTURES / "partial.puml").read_bytes()
SVG = "{http://www.w3.org/2000/svg}"


def main(binary):
    schema = json.loads(SCHEMA.read_text())
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema)

    schema_v2 = json.loads(SCHEMA.with_name("inspection-v2.schema.json").read_text())
    Draft202012Validator.check_schema(schema_v2)
    validator_v2 = Draft202012Validator(schema_v2, format_checker=Draft202012Validator.FORMAT_CHECKER)

    def call(*args, source=None, expect=0):
        result = subprocess.run(
            [binary, *args], input=source, cwd=FIXTURES, capture_output=True, check=False
        )
        assert result.returncode == expect, (args, expect, result)
        return result

    def inspect(view, *args, source=None, version=1):
        wire = ["--schema-version", "2"] if version == 2 else []
        result = call("inspect", *INPUT, "--view", view, *wire, *args, source=source)
        assert not result.stderr, result.stderr
        value = json.loads(result.stdout)
        (validator_v2 if version == 2 else validator).validate(value)
        return value

    def authored(span, sources):
        data = sources[span["source_id"]]
        start, end = span["start"], span["end"]
        assert 0 <= start <= end <= len(data), span
        return data[start:end].decode()

    def svg_labels(data):
        node = ElementTree.fromstring(data)
        assert node.tag == SVG + "svg"
        assert float(node.attrib["width"]) > 0 and float(node.attrib["height"]) > 0
        assert node.findall(".//" + SVG + "path")
        return [label.text for label in node.iter(SVG + "title")]

    info = json.loads(call("capabilities").stdout)
    assert info["notations"] == ["plantuml"]
    assert info["families"] == ["diagrs.structural", "diagrs.sequence"]
    assert info["layouts"] == {"diagrs.structural": ["elk"], "diagrs.sequence": ["sequence"]}
    assert info["exporters"] == ["svg", "png"]
    assert info["inspection_schema_version"] == 1
    assert info["inspection_schema_versions"] == [1, 2]
    call("inspect", *INPUT, "--schema-version", "3", "-", source=MIXED, expect=2)
    assert not call("check", *INPUT, "-", source=MIXED).stdout

    mixed = inspect("model", "-", source=MIXED)
    assert mixed == inspect("model", "-", source=MIXED)
    assert mixed["source_id"] == "<stdin>" and not mixed["diagnostics"]
    structural, sequence = mixed["blocks"]
    assert [block["id"] for block in (structural, sequence)] == [1, 2]
    assert [block["family"] for block in (structural, sequence)] == info["families"]
    assert [block["completeness"] for block in (structural, sequence)] == ["complete"] * 2
    sources = {"<stdin>": MIXED}
    for block in (structural, sequence):
        text = authored(block["source"], sources)
        assert text.startswith("@startuml") and text.endswith("@enduml"), text
    assert structural["source"]["end"] < sequence["source"]["start"]
    elements = {item["alias"]: item for item in structural["data"]["elements"]}
    assert elements["api"]["parent"] == elements["sales"]["id"]
    assert elements["api"]["name"] == "Café API"
    assert authored(elements["api"]["origin"]["authored"], sources) == 'component "Café API" as api'
    relation, = structural["data"]["relations"]
    assert (relation["from"], relation["to"]) == (elements["api"]["id"], elements["billing"]["id"])
    assert authored(relation["origin"]["authored"], sources) == "api --> billing : invoice"

    facts = sequence["data"]
    participants = {item["alias"]: item for item in facts["participants"]}
    assert participants["client"]["name"] == "Élodie"
    assert authored(participants["client"]["origin"]["authored"], sources) == 'actor "Élodie" as client'
    events = {item["id"]: item for item in facts["events"]}
    branches = {item["id"]: item for item in facts["branches"]}
    alt_id, = branches[facts["root_branch"]]["events"]
    yes, no = events[alt_id]["fact"]["branches"]
    assert [[events[i]["fact"]["label"] for i in branches[b]["events"]] for b in (yes, no)] == [
        ["submit", "receipt"], ["denied"]
    ]
    first = events[branches[yes]["events"][0]]
    assert first["branch"] == yes
    assert first["fact"]["source"]["id"] == participants["client"]["id"]
    assert first["fact"]["target"]["id"] == participants["service"]["id"]
    assert authored(first["origin"]["authored"], sources) == "client -> service : submit"

    ast = inspect("ast", "mixed.puml")
    assert ast["source_id"] == "mixed.puml"
    assert [block["data"]["diagram_kind"] for block in ast["blocks"]] == ["component", "sequence"]
    assert [node["syntax"]["kind"] for node in ast["blocks"][1]["data"]["nodes"]] == [
        "participant", "participant", "alt", "message", "message", "else", "message", "end"
    ]
    command = ast["blocks"][1]["data"]["nodes"][3]
    assert command["syntax"]["arrow"] == "->"
    assert command["text"] == authored(command["origin"]["location"], {"mixed.puml": MIXED})

    recovered = inspect("model", "-", source=PARTIAL)
    bad, good = recovered["blocks"]
    assert (bad["id"], bad["completeness"], good["id"], good["completeness"]) == (1, "partial", 2, "complete")
    diagnostic, = bad["diagnostics"]
    assert diagnostic["kind"] == "policy_denied"
    assert authored(diagnostic["source"], {"<stdin>": PARTIAL}) == "!include denied.iuml"
    assert len(bad["data"]["relations"]) == len(good["data"]["events"]) == 1
    assert not good["diagnostics"]
    assert b"PolicyDenied" in call("check", *INPUT, "-", source=PARTIAL, expect=1).stderr
    assert any(node["syntax"]["kind"] == "recovery"
               for node in inspect("ast", "-", source=PARTIAL)["blocks"][0]["data"]["nodes"])
    restored = inspect("model", "--allow-local", str(FIXTURES), "-", source=PARTIAL)
    included = next(item for item in restored["blocks"][0]["data"]["elements"] if item["alias"] == "included")
    included_range = included["origin"]["authored"]
    assert included_range["source_id"] == str((FIXTURES / "denied.iuml").resolve())
    assert authored(included_range, {included_range["source_id"]: (FIXTURES / "denied.iuml").read_bytes()}) == (
        'component "Included" as included'
    )
    assert restored["blocks"][0]["completeness"] == "complete"

    for view, path in (("ast", "mixed.puml"), ("model", "mixed.puml"), ("model", "invalid.puml")):
        v2 = inspect(view, path, version=2)
        assert v2["schema_version"] == 2
        for block in v2["blocks"]:
            projection = block.pop("projection")
            if block["data"] is None:
                assert projection == {"status": "missing_model"}
            else:
                assert projection["status"] == "available"
                assert projection["schema_id"].startswith("urn:diagrs:")
        v2["schema_version"] = 1
        legacy = inspect(view, path)
        if view == "model":
            assert v2 == legacy
        else:
            assert [b["source"] for b in v2["blocks"]] == [b["source"] for b in legacy["blocks"]]

    with tempfile.TemporaryDirectory() as output:
        directory = Path(output)
        allowed = directory / "allowed"
        allowed.mkdir()
        (directory / "outside.iuml").write_text("component Outside")
        (allowed / "link.iuml").symlink_to(directory / "outside.iuml")
        entry = allowed / "entry.puml"
        entry.write_text("@startuml\ncomponent Inside\n!include link.iuml\n@enduml\n")
        escaped, = inspect("model", "--allow-local", str(allowed), str(entry))["blocks"]
        assert [item["name"] for item in escaped["data"]["elements"]] == ["Inside"]
        assert escaped["diagnostics"][0]["kind"] == "policy_denied"

    url_input = b"@startuml\ncomponent A\n!include https://example.invalid/input.iuml\n@enduml\n"
    for optional, kind in (([], "policy_denied"), (["--allow-urls"], "unsupported")):
        block, = inspect("model", *optional, "-", source=url_input)["blocks"]
        diagnostic, = block["diagnostics"]
        assert diagnostic["kind"] == kind
        assert authored(diagnostic["source"], {"<stdin>": url_input}).startswith("!include https:")

    c4 = FIXTURES.parent / "plantuml-baseline/cases/c4-container/input.puml"
    c4_grants = ["--allow-bundled-libraries", "--allow-macros-and-procedures",
                 "--allow-functions-and-expressions", "--allow-conditionals", "--allow-loops"]
    c4_model, = inspect("model", *c4_grants, str(c4))["blocks"]
    assert c4_model["completeness"] == "complete", c4_model["diagnostics"]
    c4_api = next(item for item in c4_model["data"]["elements"] if item["alias"] == "Api")
    origin = c4_api["origin"]
    assert origin["authored"]["source_id"].startswith("<stdlib>/")
    assert origin["location"]["source_id"] == str(c4)
    assert origin["invocations"] and origin["includes"]

    bad_marker = b"@enduml\n" + MIXED
    document_error = inspect("model", "-", source=bad_marker)
    assert len(document_error["blocks"]) == 2
    diagnostic, = document_error["diagnostics"]
    assert authored(diagnostic["source"], {"<stdin>": bad_marker}) == "@enduml"
    empty = inspect("model", "-", source=b"unrecognized")
    assert not empty["blocks"] and empty["diagnostics"][0]["kind"] == "unrecognized"
    call("check", *INPUT, "-", source=bad_marker, expect=1)

    render = ["render", *INPUT]
    assert not call(*render, "--block", "1", "--format", "svg", "-", source=PARTIAL, expect=1).stdout
    assert "Élodie" in svg_labels(
        call(*render, "--block", "2", "--format", "svg", "-", source=PARTIAL).stdout
    )
    component_svg = call(*render, "--block", "1", "--layout", "elk", "--format", "svg", "-", source=MIXED)
    labels = svg_labels(component_svg.stdout)
    assert "Café API" in labels and "Élodie" not in labels, labels
    assert not call(*render, "--format", "svg", "-", source=MIXED, expect=2).stdout
    for invalid in ("0", "3"):
        assert not call(*render, "--block", invalid, "--format", "svg", "-", source=MIXED, expect=2).stdout
    assert b"MissingEngine" in call(
        *render, "--block", "1", "--layout", "sequence", "--format", "svg", "-", source=MIXED, expect=3
    ).stderr
    requested = MIXED.replace(b"@startuml\n", b"@startuml\n!pragma layout unknown-engine\n", 1)
    assert b"unknown-engine" in call(
        *render, "--block", "1", "--format", "svg", "-", source=requested, expect=3
    ).stderr
    assert call(*render, "--block", "1", "--layout", "elk", "--format", "svg", "-", source=requested).stdout == (
        component_svg.stdout
    )

    with tempfile.TemporaryDirectory() as output:
        png = Path(output) / "sequence.png"
        result = call(*render, "--block", "2", "--format", "png", "-o", str(png), "-", source=MIXED)
        assert not result.stdout
        expected = call(*render, "--format", "png", "-", source=MIXED[sequence["source"]["start"]:]).stdout
        assert png.read_bytes() == expected
        with Image.open(io.BytesIO(expected)) as image:
            image.load()
            assert image.format == "PNG" and min(image.size) > 0
            colors = image.getcolors(maxcolors=2)
            assert colors is None or len(colors) > 1

    assert not call("check", *INPUT, "no-such-fixture.puml", expect=2).stdout
    print("Portable inspection, recovery, strict check, capabilities and selected SVG/PNG passed")


if __name__ == "__main__":
    main(str(Path(sys.argv[1]).resolve()))
