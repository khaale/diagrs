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
    validators = {}
    for version in (1, 2):
        schema = json.loads(SCHEMA.with_name(f"inspection-v{version}.schema.json").read_text())
        Draft202012Validator.check_schema(schema)
        validators[version] = Draft202012Validator(schema, format_checker=Draft202012Validator.FORMAT_CHECKER)

    def call(*args, source=None, expect=0):
        result = subprocess.run(
            [binary, *args], input=source, cwd=FIXTURES, capture_output=True, check=False
        )
        assert result.returncode == expect, (args, expect, result)
        return result

    def inspect(view, *args, source=None, version=None):
        selection = [] if version is None else ["--schema-version", str(version)]
        result = call("inspect", *INPUT, "--view", view, *selection, *args, source=source)
        assert not result.stderr, result.stderr
        value = json.loads(result.stdout)
        validators[version or 1].validate(value)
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
    assert info["families"] == [
        "diagrs.structural", "diagrs.sequence", "diagrs.activity", "diagrs.state", "diagrs.timing",
        "diagrs.structural.class", "diagrs.structural.object",
        "diagrs.structural.use-case", "diagrs.structural.deployment",
        "diagrs.files", "diagrs.structured-data",
    ]
    structural_engines = ["elk", "graphviz", "graphviz-rust"] if sys.platform in ("darwin", "linux") else ["elk", "graphviz-rust"]
    assert info["layouts"] == {
        "diagrs.structural": structural_engines,
        "diagrs.structural.class": structural_engines,
        "diagrs.structural.object": structural_engines,
        "diagrs.structural.use-case": structural_engines,
        "diagrs.structural.deployment": structural_engines,
        "diagrs.sequence": ["sequence"], "diagrs.activity": ["activity"],
        "diagrs.state": ["elk"], "diagrs.timing": ["timing"],
        "diagrs.files": ["outline"], "diagrs.structured-data": ["outline"],
    }
    assert info["exporters"] == ["svg", "png"]
    assert info["inspection_schema_version"] == 1
    assert info["inspection_schema_versions"] == [1, 2]
    assert not call("check", *INPUT, "-", source=MIXED).stdout

    mixed = inspect("model", "-", source=MIXED)
    assert mixed == inspect("model", "-", source=MIXED)
    assert mixed["source_id"] == "<stdin>" and not mixed["diagnostics"]
    structural, sequence = mixed["blocks"]
    assert [block["id"] for block in (structural, sequence)] == [1, 2]
    assert [block["family"] for block in (structural, sequence)] == info["families"][:2]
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

    v1 = inspect("ast", "shared.puml")
    assert v1 == inspect("ast", "shared.puml", version=1)
    v2 = inspect("ast", "shared.puml", version=2)
    assert [block["completeness"] for block in v1["blocks"]] == ["complete", "complete"]
    assert [block["completeness"] for block in v2["blocks"]] == ["complete", "complete"]
    shared_source = {"shared.puml": (FIXTURES / "shared.puml").read_bytes()}
    for old, new in zip(v1["blocks"], v2["blocks"], strict=True):
        assert old["diagnostics"] == new["diagnostics"] == []
        assert new["projection"] == {"status": "available", "schema_id": "urn:diagrs:plantuml-ast:2"}
        for before, after in zip(old["data"]["nodes"], new["data"]["nodes"], strict=True):
            assert before["origin"] == after["origin"]
            assert before["text"] == after["text"] == authored(after["origin"]["location"], shared_source)
            if after["syntax"]["kind"] == "shared":
                assert before["syntax"]["kind"] == "recovery"
                assert before["syntax"]["diagnostic"]["source"] == before["origin"]["location"]
    syntax = [[node["syntax"] for node in block["data"]["nodes"]] for block in v2["blocks"]]
    commands = [node["command"] for block in syntax for node in block if node["kind"] == "shared"]
    assert {command["kind"] for command in commands} == {
        "annotation", "skin_start", "skin_param", "skin_end", "orientation", "sprite",
        "text_line", "end_text", "group_start", "group_end", "visibility", "link",
    }
    assert {"kind": "annotation", "annotation_kind": "note", "placement": "over",
            "targets": ["client", "Ledger"], "text": "Review"} in commands
    assert {"kind": "link", "target": "api"} in commands
    assert {"kind": "skin_param", "scope": "component", "name": "FontColor", "value": "#243447"} in commands
    component = next(node for node in syntax[0] if node.get("alias") == "api")
    assert component["color"] == "#bada55" and component["stereotypes"] == ["critical"]
    participant = next(node for node in syntax[1] if node.get("alias") == "client")
    assert participant["color"] == "#aabbcc" and participant["stereotypes"] == ["external"]
    assert next(node for node in syntax[1] if node.get("name") == "Ledger")["color"] is None
    old_model = inspect("model", "shared.puml")
    new_model = inspect("model", "shared.puml", version=2)
    for block in new_model["blocks"]:
        assert block.pop("projection") == {
            "status": "available", "schema_id": f"urn:diagrs:{block['data']['kind']}:1",
        }
    sequence_box, = new_model["blocks"][1]["data"].pop("participant_boxes")
    assert sequence_box["id"] == 0 and sequence_box["parent"] is None
    assert sequence_box["label"] == "Billing boundary"
    assert sequence_box["members"] == [0, 1]
    assert authored(sequence_box["origin"]["authored"], shared_source) == 'box "Billing boundary"'
    assert authored(sequence_box["end"]["authored"], shared_source) == "end box"
    assert new_model == {**old_model, "schema_version": 2}
    call("inspect", *INPUT, "--view", "ast", "--schema-version", "3", "shared.puml", expect=2)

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

    behavioral = (FIXTURES.parent / "plantuml-baseline/cases/m8-mixed/input.puml").read_bytes()
    model = inspect("model", "-", source=behavioral, version=2)["blocks"]
    assert [block["family"] for block in model] == [
        "diagrs.state", "diagrs.activity", "diagrs.timing", "diagrs.sequence", "diagrs.structural"
    ]
    assert [block["completeness"] for block in model] == [
        "complete", "partial", "partial", "complete", "complete"
    ]
    assert [block["projection"]["schema_id"] for block in model[:3]] == [
        "urn:diagrs:state:1", "urn:diagrs:activity:1", "urn:diagrs:timing:1"
    ]
    ast = inspect("ast", "-", source=behavioral, version=2)["blocks"]
    for block, family in zip(ast[:3], ("state", "activity", "timing"), strict=True):
        assert block["data"]["diagram_kind"] == family
        assert block["data"]["nodes"][0]["syntax"]["kind"] == family
    assert all(block["data"] is None for block in inspect("model", "-", source=behavioral)["blocks"][:3])
    mixed_activity = (FIXTURES.parent / "plantuml-baseline/cases/mixed-sequence-activity/input.puml").read_bytes()
    assert not call("check", *INPUT, "-", source=mixed_activity).stderr
    sequence_svg = call("render", *INPUT, "--block", "1", "--format", "svg", "-", source=mixed_activity)
    activity_svg = call("render", *INPUT, "--block", "2", "--layout", "activity", "--format", "svg", "-", source=mixed_activity)
    assert "request" in svg_labels(sequence_svg.stdout)
    assert svg_labels(activity_svg.stdout) == ["Process request"]
    activity_png = call("render", *INPUT, "--block", "2", "--format", "png", "-", source=mixed_activity)
    with Image.open(io.BytesIO(activity_png.stdout)) as image:
        image.load()
        assert image.format == "PNG" and len(image.getcolors(image.width * image.height)) > 1
    partial_activity = call("render", *INPUT, "--block", "2", "--format", "svg", "-", source=behavioral, expect=1)
    fork = behavioral.index(b"\nfork\n") + 1
    assert not partial_activity.stdout
    assert f"<stdin>:{fork}..{fork + 4}: Unsupported:".encode() in partial_activity.stderr

    uml_cases = FIXTURES.parent / "plantuml-baseline/cases"
    mixed_uml = (uml_cases / "m7p-mixed/input.puml").read_bytes()
    model = inspect("model", "-", source=mixed_uml, version=2)["blocks"]
    ast = inspect("ast", "-", source=mixed_uml, version=2)["blocks"]
    legacy = inspect("model", "-", source=mixed_uml)["blocks"]
    for i, (kind, key) in enumerate((
        ("class", "class"), ("object", "object"),
        ("use_case", "use-case"), ("deployment", "deployment"),
    )):
        assert model[i]["family"] == f"diagrs.structural.{key}"
        assert model[i]["data"]["payload"]["kind"] == ast[i]["data"]["diagram_kind"] == kind
        assert model[i]["projection"] == {"status": "available", "schema_id": "urn:diagrs-structural:uml:1"}
        assert legacy[i]["family"] == model[i]["family"] and legacy[i]["data"] is None
    assert model[0]["completeness"] == "partial"
    assert all(block["completeness"] == "complete" for block in model[1:])
    assert not call("check", *INPUT, str(uml_cases / "m7p-class/input.puml")).stderr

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
    for optional in ([], ["--allow-urls"]):
        block, = inspect("model", *optional, "-", source=url_input)["blocks"]
        diagnostic, = block["diagnostics"]
        assert diagnostic["kind"] == "policy_denied"
        assert ("destination refused by resolver" in diagnostic["message"]) == bool(optional)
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
    data_dir = FIXTURES.parent
    for filename, block, family, label in [
        ("plantuml-files-json/interleaved.puml", 1, "diagrs.files", "same.txt"),
        ("plantuml-files-json/nested.puml", 1, "diagrs.structured-data", "clé"),
        ("plantuml-files-json/array.puml", 1, "diagrs.structured-data", "second"),
        ("plantuml-files-json/recovery.puml", 2, "diagrs.files", "next.txt"),
        ("plantuml-yaml/nested.puml", 1, "diagrs.structured-data", 'été "quoted" # data'),
    ]:
        source = (data_dir / filename).read_bytes()
        v1 = inspect("model", "-", source=source)
        v2 = inspect("model", "-", source=source, version=2)
        assert v1["blocks"][block - 1]["data"] is None
        projected = v2["blocks"][block - 1]
        assert projected["family"] == family and projected["projection"]["status"] == "available"
        if block == 2:
            invalid = v2["blocks"][0]
            assert invalid["projection"]["status"] == "missing_model"
            assert authored(invalid["diagnostics"][0]["source"], {"<stdin>": source}) == "]"
            assert not call(*render, "--block", "1", "--format", "svg", "-", source=source, expect=1).stdout
        args = ["--block", str(block), "--layout", "outline"]
        assert label in svg_labels(call(*render, *args, "--format", "svg", "-", source=source).stdout)
        with Image.open(io.BytesIO(call(*render, *args, "--format", "png", "-", source=source).stdout)) as image:
            image.load()
            assert image.format == "PNG" and min(image.size) > 1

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

    linked = (FIXTURES.parent / "rich-text/linked-card.puml").read_bytes()
    for version in (1, 2):
        linked_block, = inspect("model", "-", source=linked, version=version)["blocks"]
        assert linked_block["family"] == "diagrs.structural"
        assert linked_block["completeness"] == "complete"
    svg = ElementTree.fromstring(call(*render, "--format", "svg", "-", source=linked).stdout)
    links = {item.attrib["href"]: item for item in svg.iter(SVG + "a")}
    assert set(links) == {f"https://example.test/{part}" for part in ("frame", "inline", "note")}
    assert any(rect.get("fill") == "#add8e6" for rect in links["https://example.test/frame"].iter(SVG + "rect"))
    for link in links.values():
        assert len(list(link.iter(SVG + "a"))) == 1
    png = call(*render, "--format", "png", "-", source=linked).stdout
    with Image.open(io.BytesIO(png)) as image:
        colors = image.convert("RGBA").getcolors(image.width * image.height)
        assert any(color == (173, 216, 230, 255) for _, color in colors)

    assert not call("check", *INPUT, "no-such-fixture.puml", expect=2).stdout
    print("Portable inspection, recovery, strict check, capabilities and selected SVG/PNG passed")


if __name__ == "__main__":
    main(str(Path(sys.argv[1]).resolve()))
