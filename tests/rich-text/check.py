#!/usr/bin/env python3
"""Replay the pinned Creole inventory and render both sides of the gallery."""
import argparse
import concurrent.futures
from collections import Counter
import hashlib
import io
import json
import math
import os
from pathlib import Path
import re
import subprocess
from xml.etree import ElementTree as ET

HERE = Path(__file__).resolve().parent
ORACLE_SHA = "7a3eacbccd08311f14b107b1254e179adc1f81fa8bd52bbaf563a37f00ea026f"
NAMESPACE = {"s": "http://www.w3.org/2000/svg"}
XLINK = "{http://www.w3.org/1999/xlink}href"
CASES = (
    "mixed", "component", "legacy", "document", "multiline", "tables",
    "resources", "permutations", "image-attributes", "artwork", "delay-return",
    "webp", "activity", "component-shapes", "unicode-emoji",
)


def run(argv, source, check=True, env=None):
    return subprocess.run(argv, cwd=HERE, input=source, capture_output=True, timeout=30, check=check, env=env)


def parsed(data):
    doc = ET.fromstring(data)
    assert doc.tag == f"{{{NAMESPACE['s']}}}svg", doc.tag
    return doc


def elements(doc, tag):
    return doc.findall(f".//s:{tag}", NAMESPACE)


def content(doc, tag, text):
    return next(e for e in elements(doc, tag) if (e.text or "").strip() == text)


def verify_java(name, doc):
    def text(value):
        return content(doc, "text", value)

    def has_link(address):
        return any(e.get("href") == address or e.get(XLINK) == address for e in elements(doc, "a"))

    if name == "mixed":
        assert text("Bold").get("font-weight") == "bold"
        assert text("italic").get("font-weight") == "bold" and text("italic").get("font-style") == "italic"
        assert text("strike").get("text-decoration") == "line-through"
        assert text("wave").get("text-decoration") == "wavy underline"
        assert text("large").get("fill") == "#FF0000" and text("large").get("font-size") == "24"
        assert float(text("next").get("y")) > float(text("__guide__").get("y"))
        assert has_link("https://example.test/a?x=1&y=2")
    elif name == "component":
        assert text("Release guide").get("font-weight") == "bold"
        assert text("Gateway").get("font-style") == "italic"
        assert text("Evidence").get("font-weight") == "bold"
        assert float(text("Evidence").get("x")) > float(text("Item").get("x"))
        assert float(text("Guide").get("y")) > float(text("one").get("y"))
        assert float(text("Nested").get("x")) > float(text("Entry point").get("x"))
        assert float(text("Child").get("x")) > float(text("Parent").get("x"))
        assert "monospace" in text("**literal**\u00a0<img:forbidden.png>").get("font-family")
        assert {("3", "3"), ("16", "12")} <= {(e.get("width"), e.get("height")) for e in elements(doc, "image")}
        assert has_link("https://example.test/guide")
        assert text("Heavy") is not None
        assert any("stroke-width:0.5;" in e.get("style", "") for e in elements(doc, "line"))
    elif name == "legacy":
        assert text("Label").get("fill") == "#0000FF" and text("Label").get("font-size") == "20"
        strokes = {e.get("x1"): e for e in elements(doc, "line")}
        assert "#FF0000" in strokes[text("under").get("x")].get("style")
        assert "#008000" in strokes[text("strike").get("x")].get("style")
        assert text("wave").get("text-decoration") == "wavy underline"
        assert text("normal").get("font-weight") is None
        assert text("bold //crossed").get("font-weight") == "bold"
        assert text("prefix **open suffix").get("font-weight") is None
        assert text("Mono").get("font-family") == "monospace"
        assert text("**literal**").get("font-weight") is None
        assert text("inline").get("font-weight") == "bold"
    elif name == "document":
        assert float(text("Release notes").get("font-size")) > float(text("Small print").get("font-size"))
        assert text("service").get("font-weight") == "bold"
        assert text("Creole").get("font-style") == "italic"
    elif name == "multiline":
        assert text("Overview").get("font-weight") == "bold"
        assert float(text("Nested").get("y")) > float(text("First").get("y"))
        assert elements(doc, "ellipse") and text("Section") is not None

    elif name == "tables":
        assert text("Debit").get("font-weight") is None
        assert text("Total").get("font-weight") == "bold"
        assert float(text("Debit").get("x")) > float(text("8").get("x"))
        assert text("Credit").get("font-weight") is None
    elif name == "resources":
        sizes = [(e.get("width"), e.get("height")) for e in elements(doc, "image")]
        assert sizes.count(("8", "6")) == 3 and sizes.count(("16", "12")) == 1
        assert sizes.count(("16", "8")) == 2 and sizes.count(("17", "9")) == 2
        assert has_link("https://example.test/guide")
    elif name == "permutations":
        assert text("Permuted").get("font-size") == "20"
        assert text("Permuted").get("fill") == "#0000FF"
        assert text("Escaped _").get("text-decoration") is None
        assert text("underlined").get("text-decoration") == "underline"
        for value in ("<b>literal</b>", "**literal**", "~~waved~~", "SpaceFont"):
            assert text(value).get("font-family") == "monospace"
        assert text("nested").get("font-weight") == "bold"
        assert text("nested").get("fill") == "#FF0000"
        assert text("inside").get("fill") == "#0000FF"
        assert text("outside</font>").get("fill") == "#000000"
        assert text("SpaceColor").get("fill") == "#FF0000"
        assert text("Second").get("font-weight") == "bold"
        assert text("Second").get("font-style") == "italic"
        assert text("Third</i>").get("font-style") is None
        assert text("<b nonsense>Invalid</b>").get("font-weight") is None
        assert text("Recovered").get("font-weight") == "bold"
    elif name == "image-attributes":
        assert not elements(doc, "image")
        assert sum((e.text or "") == "(Cannot\u00a0decode)" for e in elements(doc, "text")) == 3
    elif name == "artwork":
        sizes = [(e.get("width"), e.get("height")) for e in elements(doc, "image")]
        assert {("13", "16"), ("12", "9"), ("16", "12"), ("18", "12")} <= set(sizes)
        assert any(e.get("fill") == "#FFB000" for e in elements(doc, "ellipse"))
        assert has_link("https://example.test/guide")
    elif name == "delay-return":
        assert text("long delay").get("text-decoration") == "wavy underline"
        assert text("Wait").get("font-size") == "18"
        assert text("retry window").get("font-style") == "italic"
        assert text("worker").get("font-weight") == "bold"
        messages = [e for e in elements(doc, "g") if e.get("class") == "message"]
        assert [(e.get("data-entity-1"), e.get("data-entity-2")) for e in messages[3:6]] == [
            ("part3", "part2"), ("part2", "part1"), ("part1", "part2"),
        ]
        assert all(any("stroke-dasharray:2,2" in line.get("style", "") for line in elements(e, "line"))
                   for e in messages[3:6])
        assert any("stroke-dasharray:1,4" in line.get("style", "") for line in elements(doc, "line"))
        assert has_link("https://example.test/guide")
    elif name == "webp":
        sizes = [(e.get("width"), e.get("height")) for e in elements(doc, "image")]
        assert sizes == [("24", "18"), ("24", "18"), ("8", "6"), ("8", "6")]
        assert has_link("https://example.test/guide")
    elif name == "activity":
        assert text("Intake").get("font-weight") == "bold"
        assert text("Ready?").get("font-weight") == "bold"
        assert all(text(guard).get("font-style") == "italic" for guard in ("yes", "no"))
        assert float(text("Marker Third Level").get("x")) > float(text("Marker Inner").get("x"))
        assert len(elements(doc, "image")) == 1
        assert has_link("https://example.test/guide")
    elif name == "component-shapes":
        assert text("Dispatcher").get("font-weight") == "bold"
        assert text("Extra-large heading").get("font-weight") == "bold"
        assert text("Small heading").get("font-style") == "italic"
        assert float(text("Marker Inner").get("x")) > float(text("Marker One").get("x"))
        assert text("legacy").get("text-decoration") == "underline"
    elif name == "unicode-emoji":
        source = (HERE / "unicode-emoji.puml").read_text()
        authored = Counter(c for c in source if ord(c) > 127)
        visible = Counter(c for e in elements(doc, "text") for c in e.text or "" if c in authored)
        assert visible == authored


def verify_diagrs(name, doc):
    wanted = {
        "mixed": ["Bold", "italic", "strike", "wave", "large", "__guide__", "next"],
        "component": ["Release guide", "Gateway", "Item", "Evidence", "Guide", "Nested", "Reviewed"],
        "legacy": ["Label", "under", "strike", "wave", "normal", "prefix **open suffix", "bold //crossed"],
        "document": ["Release notes", "Small print", "service", "Creole", "Item", "Child"],
        "multiline": ["Overview", "First", "Nested", "Section", "Sent"],
        "tables": ["Debit", "Credit", "Total", "Difference"],
        "resources": ["Publisher", "JPEG", "GIF", "Guide", "Snapshot", "Evidence"],
        "permutations": ["Permuted", "underlined", "italic", "nested", "inside",
                         "outside</font>", "SpaceColor", "SpaceFont", "Second", "Third</i>",
                         "<b nonsense>Invalid</b>", "Recovered"],
        "image-attributes": ["Alignment", "Following line"],
        "artwork": ["Publisher", "Snapshot", "Palette", "Inline shapes", "Guide"],
        "delay-return": ["long delay", "Wait", "retry window", "worker", "Guide", "broker",
                         "plain response", "subsequent"],
        "webp": ["Badge", "Image", "Guide"],
        "activity": ["Intake", "Marker One", "Marker Inner", "Marker Third Level",
                     "Marker Ordered Child", "Ready?", "yes", "no", "Rule Title", "Guide"],
        "component-shapes": ["Dispatcher", "Extra-large heading", "Small heading",
                             "Marker One", "Marker Inner", "Rule Title", "legacy"],
        "unicode-emoji": ["Literal emoji", "Visible", "beside text"],
    }
    for value in wanted[name]:
        assert content(doc, "title", value) is not None
    if name in {"mixed", "component"}:
        anchor, = elements(doc, "a")
        target = "https://example.test/a?x=1&y=2" if name == "mixed" else "https://example.test/guide"
        assert anchor.get("href") == target
        assert any(rect.get("pointer-events") == "all" for rect in elements(anchor, "rect"))
    if name == "mixed":
        parents = {child: parent for parent in doc.iter() for child in parent}
        assert parents[parents[content(doc, "title", "large")]].get("fill") == "#ff0000"
        assert any("C" in e.get("d", "") and e.get("stroke") != "none" for e in elements(doc, "path"))
    if name == "component":
        assert any(e.get("width") == "16" and e.get("height") == "12" for e in elements(doc, "image"))
        assert any(e.get("stroke") == "#0000ff" for e in elements(doc, "path"))
        assert any(e.get("stroke-width") == "0.5" and e.get("d", "").count("M") == 2 for e in elements(doc, "path"))
    if name == "legacy":
        assert all(not e.get("href", "").startswith("javascript:") for e in elements(doc, "a"))
    if name == "resources":
        sizes = [(e.get("width"), e.get("height")) for e in elements(doc, "image")]
        assert sizes.count(("8", "6")) == 3 and sizes.count(("16", "12")) == 1
        assert any(e.get("href") == "https://example.test/guide" for e in elements(doc, "a"))
        parents = {child: parent for parent in doc.iter() for child in parent}
        assert any(
            e.get("opacity") is not None
            and (e.get("width"), e.get("height")) == ("2", "2")
            and parents[e].get("fill") == "#ff0000"
            for e in elements(doc, "rect")
        ), "Missing scaled tinted sprite pixels"
    if name == "permutations":
        parents = {child: parent for parent in doc.iter() for child in parent}
        for value, fill in (("Permuted", "#0000ff"), ("nested", "#ff0000"),
                            ("inside", "#0000ff"), ("SpaceColor", "#ff0000")):
            assert parents[parents[content(doc, "title", value)]].get("fill") == fill
    if name == "image-attributes":
        images = elements(doc, "image")
        assert len(images) == 3
        assert all((e.get("width"), e.get("height")) == ("8", "6") for e in images)
        parents = {child: parent for parent in doc.iter() for child in parent}
        ys = [float(re.findall(r"-?\d+(?:\.\d+)?", parents[e].get("transform"))[1])
              for e in images]
        assert ys[0] < ys[1] < ys[2]
        assert abs(ys[1] - (ys[0] + ys[2]) / 2) <= 0.001
    if name == "artwork":
        images = {(e.get("width"), e.get("height")): e.get(XLINK) for e in elements(doc, "image")}
        assert images["16", "12"].startswith("data:image/svg+xml;base64,")
        assert images["24", "20"].startswith("data:image/svg+xml;base64,")
        assert images["18", "12"].startswith("data:image/png;base64,")
        assert len([e for e in elements(doc, "rect") if e.get("opacity")]) > 25
    if name == "delay-return":
        assert any(e.get("href") == "https://example.test/guide" for e in elements(doc, "a"))
        assert len(elements(doc, "image")) == 1
        assert any("C" in e.get("d", "") and e.get("stroke") != "none" for e in elements(doc, "path"))
    if name in {"webp", "activity"}:
        assert any(e.get("href") == "https://example.test/guide" for e in elements(doc, "a"))
        images = elements(doc, "image")
        sizes = [(e.get("width"), e.get("height")) for e in images]
        assert sizes == ([("24", "18"), ("24", "18"), ("8", "6"), ("8", "6")] if name == "webp" else [("16", "12")])
        assert all(e.get(XLINK).startswith("data:image/png;base64,") for e in images)
    if name == "unicode-emoji":
        images = elements(doc, "image")
        assert len(images) == 41
        assert any(e.get("href") == "https://example.test/guide" for e in elements(doc, "a"))
        stopwatch = [e for e in images if e.get(XLINK).startswith("data:image/svg+xml;base64,")]
        assert sorted((e.get("width"), e.get("height")) for e in stopwatch) == [("14", "14"), ("20", "20")]


def verify_file_sprites(reference, native, block):
    labels = [("Raster", "Vector"), ("Catalog", "Delivery", "Transfer")][block - 1]
    for label in labels:
        assert content(reference, "text", label).get("font-weight") == "bold"
        assert content(native, "title", label) is not None
    expected_count = [4, 3][block - 1]
    assert len(elements(reference, "image")) == expected_count
    images = elements(native, "image")
    assert len(images) == expected_count
    assert [(e.get("width"), e.get("height")) for e in images] == [
        ("16", "12"), ("16", "12"), *[("8", "6")] * (expected_count - 2),
    ]
    assert sum(e.get(XLINK).startswith("data:image/svg+xml;base64,") for e in images) == [2, 1][block - 1]


def label_positions(doc):
    """Track absolute positions of diagrs SVG text groups."""
    positions = {}

    def visit(node, x, y):
        transform = node.get("transform", "")
        move = re.fullmatch(r"translate\(([^, ]+)[ ,]+([^ )]+)\)", transform)
        if move:
            x += float(move[1])
            y += float(move[2])
        for child in node:
            if child.tag == f"{{{NAMESPACE['s']}}}title":
                positions[child.text] = (x, y)
            visit(child, x, y)

    visit(doc, 0, 0)
    return positions


def verify_activity_annotations(reference, native, block):
    labels = [
        ("Activity desk", "Before work", "Evidence", "Decision note", "Conditional summary", "Legend item"),
        ("Legacy activity", "Legacy left", "Legacy right", "Legacy prelude"),
    ][block - 1]
    for label in labels:
        assert content(reference, "text", label).get("font-weight") == "bold"
        content(native, "title", label)
    for svg, tag in ((reference, "text"), (native, "title")):
        assert all((node.text or "").strip() != "Superseded leading note" for node in elements(svg, tag))

    java = {e.text.strip(): (float(e.get("x")), float(e.get("y")))
            for e in elements(reference, "text") if e.text and e.text.strip()}
    candidate = label_positions(native)
    for positions in (java, candidate):
        x = lambda name: positions[name][0]
        y = lambda name: positions[name][1]
        if block == 1:
            assert y("Activity desk") < y("Before work") < y("Load")
            assert x("Evidence") < x("Load")
            assert x("Decision note") > x("Ready?")
            assert x("Conditional summary") > x("Documents ready?")
            assert y("Conditional summary") < y("Archive")
            assert x("Review reminder") > x("Review")
            assert y("Ready?") < y("Review reminder") < y("Documents ready?")
            assert y("Finish") < y("Legend item")
        else:
            assert y("Legacy prelude") < y("Legacy activity")
            assert x("Legacy right") > x("Legacy activity")
            assert x("Legacy left") < x("Finish")
            assert y("Legacy right") < y("Legacy left")

    svg_sizes = lambda svg: {(e.get("width"), e.get("height")) for e in elements(svg, "image")}
    sprite_cells = [e for e in elements(native, "rect") if e.get("opacity") == "1"]
    if block == 1:
        assert {("6", "6"), ("3", "3"), ("16", "12")} <= svg_sizes(reference)
        assert svg_sizes(native) == {("8", "6"), ("16", "12")}
        assert Counter(e.get("width") for e in sprite_cells) == {"1": 10, "2": 5}
        assert content(reference, "text", "Review reminder").get("font-style") == "italic"
        assert any(e.get("href") == "https://example.test/guide" for e in elements(native, "a"))
    else:
        assert svg_sizes(reference) == {("2", "2")}
        assert Counter(e.get("width") for e in sprite_cells) == {"1": 2}


def verify_literal(reference, native, fixture):
    if fixture == "standalone-comments":
        code = (HERE / "standalone-literal.txt").read_text().strip()
        expected = ["Before /' inline '/ After", "After a comment", "code /' inline '/ tail",
                    code, "Joined!include inactive.txt", "!literal text"]
        java = [" ".join((node.text or "").split()) for node in elements(reference, "text")]
        assert java == expected
        links = set()
    else:
        code = "**literal** <$unused> [[https://example.test/inside Code]] <img:missing.png>"
        expected = [code, "second", "Outside"]
        java = [" ".join((node.text or "").split()) for node in elements(reference, "text")]
        assert java[-4:] == [code, "", "second", "Outside"]
        links = {"https://example.test/outside"}

    visible = "".join(node.text or "" for node in elements(native, "title"))
    assert "".join(expected).replace(" ", "") in visible.replace(" ", "")
    for svg in (reference, native):
        assert {e.get("href") or e.get(XLINK) for e in elements(svg, "a")} == links
        assert not elements(svg, "image")


def verify_integration(java, cli, output):
    from PIL import Image, ImageChops

    for name in ("activity-annotations", "literal-code", "standalone-comments"):
        source = (HERE / f"{name}.puml").read_bytes()
        start = 0
        ends = re.finditer(rb"^@end(?:uml|creole)[ \t]*$", source, re.MULTILINE)
        for block, end in enumerate(ends, 1):
            body = source[start:end.end()].strip() + b"\n"
            start = end.end()
            flags = ["--block", str(block), f"{name}.puml"]
            upstream = run(java + ["-tsvg", "-pipe"], body).stdout
            native = run(cli + ["--format", "svg", *flags], None).stdout
            reference, candidate = parsed(upstream), parsed(native)
            if name == "activity-annotations":
                verify_activity_annotations(reference, candidate, block)
            else:
                verify_literal(reference, candidate, name)
            java_png = run(java + ["-tpng", "-pipe"], body).stdout
            native_png = run(cli + ["--format", "png", *flags], None).stdout
            for label, svg, png in (("upstream", upstream, java_png), ("diagrs", native, native_png)):
                with Image.open(io.BytesIO(png)) as image:
                    rgb = image.convert("RGB")
                    difference = ImageChops.difference(rgb, Image.new("RGB", rgb.size, "white"))
                    assert difference.getbbox(), (name, block, label)
                    if name == "activity-annotations" and block == 1:
                        assert any(color == (173, 216, 230) for _, color in rgb.getcolors(rgb.width * rgb.height)), label
                    if label == "diagrs":
                        assert image.size == tuple(math.ceil(float(candidate.get(dim)))
                                                   for dim in ("width", "height"))
                (output / f"{name}-{block}-{label}.svg").write_bytes(svg)
                (output / f"{name}-{block}-{label}.png").write_bytes(png)
            print(f"{name} block {block}: paired SVG and decoded PNG verified", flush=True)


def native_return_rows(doc, stroke):
    paths = elements(doc, "path")
    call, = [
        e for e in paths if e.get("stroke") == "#465b73" and e.get("fill") == "none"
        and e.get("d", "").count("L") == 1
    ]
    reply, = [e for e in paths if e.get("stroke") == stroke and e.get("fill") == "none"]
    return tuple(float(path.get("d").split()[1]) for path in (call, reply))


def verify_colored_returns(reference, native, teoz):
    reply = content(reference, "text", "Reply")
    assert reply.get("font-weight") == "bold"
    assert content(reference, "text", "Ready").get("font-style") == "italic"
    checkpoint = content(reference, "text", "checkpoint")
    assert (reply.get("y") == checkpoint.get("y")) == teoz
    java_dashes = [
        e.get("style").split(";")[0] for e in elements(reference, "line")
        if "stroke-dasharray:2,2" in e.get("style", "")
    ]
    assert java_dashes == ["stroke:#FF00FF", "stroke:#0066CC", "stroke:#0066CC"]
    paths = elements(native, "path")
    magenta = [e for e in paths if e.get("stroke") == "#ff00ff"]
    assert [e.get("fill") for e in magenta] == ["none", "#ff00ff"]
    assert magenta[0].get("d").count("M") > 2
    assert len([e for e in paths if e.get("fill") == "#0066cc"]) == 3
    checkpoint_y, reply_y = native_return_rows(native, "#ff00ff")
    assert (checkpoint_y == reply_y) == teoz
    assert any(e.get("href") == "https://example.test/guide" for e in elements(native, "a"))


def wrapper(context, payload):
    """Cover both appendices with original list and rule payloads."""
    wrapped = {
        "activity": f"@startuml\nstart\n:{payload};\nstop\n@enduml\n",
        "class": f"@startuml\nclass Entry {{\n{payload}\n}}\n@enduml\n",
        "component": f"@startuml\ncomponent Entry [\n{payload}\n]\n@enduml\n",
        "deployment": f"@startuml\nnode Entry [\n{payload}\n]\n@enduml\n",
        "use-case": f'@startuml\nusecase Entry as "{payload}"\n@enduml\n',
        "gantt": f"@startgantt\n[Entry] lasts 3 days\nnote bottom\n{payload}\nend note\n@endgantt\n",
        "object": f"@startuml\nobject Entry {{\n{payload}\n}}\n@enduml\n",
        "mindmap": f"@startmindmap\n* Entry\n**:{payload};\n@endmindmap\n",
        "nwdiag": '@startnwdiag\nnwdiag {\nnetwork Entry {\nHost [description="' + payload.replace("\n", r"\n") + '"];\n}\n}\n@endnwdiag\n',
        "note": f"@startuml\nnote as Entry\n{payload}\nend note\n@enduml\n",
        "sequence": f"@startuml\nparticipant Entry [\n{payload}\n]\nEntry -> Reader : read\n@enduml\n",
        "state": '@startuml\nstate "' + payload.replace("\n", r"\n") + '" as Entry\n[*] --> Entry\n@enduml\n',
        "wbs": f"@startwbs\n* Entry\n**:{payload};\n@endwbs\n",
    }
    return wrapped[context].encode()


def appendix(java, cli):
    contexts = ["activity", "class", "component", "deployment", "use-case", "gantt",
                "object", "mindmap", "nwdiag", "note", "sequence", "state", "wbs"]
    payloads = {
        "list": "* Marker One\n** Marker Inner\n*** Marker Third Level\n# Marker Two\n## Marker Ordered Child",
        "rule": "Above\n----\n====\n____\n....\n..Rule Title..\n==Double Title==\n--Single Title--\nBelow",
    }

    def observe(case):
        context, feature = case
        source = wrapper(context, payloads[feature])
        raw = run(java + ["-tsvg", "-pipe"], source, check=False)
        if raw.returncode:
            return f"{context}/{feature}", {"status": "oracle-error"}
        svg = parsed(raw.stdout)
        texts = [" ".join((e.text or "").split()) for e in elements(svg, "text")]
        markers = [text for text in texts if text.startswith("Marker ") or text.endswith("Title")]
        if context in {"activity", "component", "deployment", "use-case", "note", "sequence"}:
            candidate = parsed(run(cli + ["--format", "svg", "-"], source).stdout)
            titles = {(e.text or "").strip() for e in elements(candidate, "title")}
            assert markers and set(markers) <= titles, (context, feature, markers, titles)
        return f"{context}/{feature}", {
            "status": "accepted",
            "marker_text": markers,
            "bold_markers": [e.text.strip() for e in elements(svg, "text")
                             if (e.text or "").strip().startswith("Marker ") and e.get("font-weight") == "bold"],
        }

    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        return dict(pool.map(observe, ((context, feature) for feature in payloads for context in contexts)))


def guide_variants(java, cli):
    probes = json.loads((HERE / "guide-probes.json").read_text())

    def observe(item):
        name, probe = item
        source = probe["source"].encode()
        command = java
        environment = None
        if snapshot := probe.get("url_snapshot"):
            target = snapshot["target"]
            launcher = HERE.parent / "compatibility-examples" / "FixtureUrlOracle.java"
            command = [
                *java[:2], f"-Dplantuml.allowlist.url={target}",
                "--class-path", java[-1], str(launcher), "1", target, str(HERE / snapshot["file"]),
            ]
            environment = {**os.environ, "PLANTUML_SECURITY_PROFILE": "ALLOWLIST"}
        doc = parsed(run(command + ["-tsvg", "-pipe"], source, env=environment).stdout)
        try:
            for value, attrs in probe.get("text", {}).items():
                assert any(
                    (e.text or "").strip() == value
                    and all(e.get(key) == expected for key, expected in attrs.items())
                    for e in elements(doc, "text")
                ), value
            for target, tooltip in probe.get("links", {}).items():
                assert any(
                    e.get("href") == target and e.get("title") == tooltip
                    for e in elements(doc, "a")
                ), target
            assert set(probe.get("fills", [])) <= {e.get("fill") for e in doc.iter()}
            assert {tuple(size) for size in probe.get("image_sizes", [])} <= {
                (e.get("width"), e.get("height")) for e in elements(doc, "image")
            }
            for message, fills in probe.get("message_path_fills", {}).items():
                group = next(e for e in elements(doc, "g") if e.get("id") == message)
                assert set(fills) <= {e.get("fill") for e in elements(group, "path")}
            if cli and "diagrs_text" in probe:
                candidate = parsed(run(cli + ["--format", "svg", "-"], source).stdout)
                titles = {(e.text or "").strip() for e in elements(candidate, "title")}
                for value in probe["diagrs_text"]:
                    assert value in titles, (value, titles)
        except AssertionError as error:
            raise AssertionError(f"{name}: {error}") from error

    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        list(pool.map(observe, probes.items()))
    return len(probes)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--java", default="java")
    parser.add_argument("--jar", required=True, type=Path)
    parser.add_argument("--diagrs", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--integration-only", action="store_true")
    parser.add_argument("--update-appendix", action="store_true")
    args = parser.parse_args()
    args.output = args.output.resolve()
    args.output.mkdir(parents=True, exist_ok=True)
    assert hashlib.sha256(args.jar.read_bytes()).hexdigest() == ORACLE_SHA, "Unexpected oracle JAR"
    java = [args.java, "-Djava.awt.headless=true", "-jar", str(args.jar.resolve())]
    cli = [str(args.diagrs.resolve()), "render", "--notation", "plantuml", "--allow-local", str(HERE)]
    verify_integration(java, cli, args.output)
    if args.integration_only:
        return
    for name in CASES:
        path = HERE / f"{name}.puml"
        source = path.read_bytes()
        upstream = run(java + ["-tsvg", "-pipe"], source).stdout
        verify_java(name, parsed(upstream))
        native = run(cli + ["--format", "svg", path.name], None).stdout
        verify_diagrs(name, parsed(native))
        png = run(cli + ["--format", "png", path.name], None).stdout
        assert png.startswith(b"\x89PNG\r\n\x1a\n")
        for suffix, data in [("upstream.svg", upstream), ("diagrs.svg", native), ("diagrs.png", png)]:
            (args.output / f"{name}-{suffix}").write_bytes(data)
        print(f"{name}: Java SVG and diagrs SVG/PNG verified", flush=True)
    sprites = (HERE / "file-sprites.puml").read_text().split("@enduml")[:-1]
    returns = (HERE / "colored-returns.puml").read_bytes()
    extra_cases = [
        (f"file-sprites-{block}", (body.strip() + "\n@enduml\n").encode(),
         ["--block", str(block), "file-sprites.puml"], None,
         lambda reference, native, block=block: verify_file_sprites(reference, native, block))
        for block, body in enumerate(sprites, 1)
    ] + [
        (f"colored-returns-{mode}", source, ["-"], source,
         lambda reference, native, mode=mode: verify_colored_returns(reference, native, mode == "teoz"))
        for mode, source in [("teoz", returns), ("classic", returns.replace(b"teoz true", b"teoz false"))]
    ]
    for key, source, flags, stdin, verify in extra_cases:
        upstream = run(java + ["-tsvg", "-pipe"], source).stdout
        native = run(cli + ["--format", "svg", *flags], stdin).stdout
        verify(parsed(upstream), parsed(native))
        png = run(cli + ["--format", "png", *flags], stdin).stdout
        assert png.startswith(b"\x89PNG\r\n\x1a\n")
        for suffix, data in [("upstream.svg", upstream), ("diagrs.svg", native), ("diagrs.png", png)]:
            (args.output / f"{key}-{suffix}").write_bytes(data)
        print(f"{key}: Java SVG and diagrs SVG/PNG verified", flush=True)
    for row in ("note over B : **Note**", "... //wait// ..."):
        source = (f"@startuml\n!pragma teoz true\nA -> B ++ : call\n{row}\n"
                  "&return #red **Ready**\n@enduml\n").encode()
        reference = parsed(run(java + ["-tsvg", "-pipe"], source).stdout)
        assert float(content(reference, "text", "call").get("y")) < float(content(reference, "text", "Ready").get("y"))
        native = parsed(run(cli + ["--format", "svg", "-"], source).stdout)
        call_y, return_y = native_return_rows(native, "#ff0000")
        assert call_y < return_y
    print("Positioned note and delay boundaries keep Teoz returns on separate rows", flush=True)
    background = (HERE / "background.puml").read_text()
    for block, body in enumerate(background.split("@enduml")[:-1], 1):
        key = f"background-{block}"
        source = (body.strip() + "\n@enduml\n").encode()
        upstream = run(java + ["-tsvg", "-pipe"], source).stdout
        reference = parsed(upstream)
        assert content(reference, "text", "post").get("font-weight") == "bold"
        native = run(cli + ["--format", "svg", "--block", str(block), "background.puml"], None).stdout
        candidate = parsed(native)
        assert len([e for e in elements(candidate, "rect") if e.get("fill") == "#ffa500"]) == (2 if block == 1 else 1)
        png = run(cli + ["--format", "png", "--block", str(block), "background.puml"], None).stdout
        for suffix, data in [("upstream.svg", upstream), ("diagrs.svg", native), ("diagrs.png", png)]:
            (args.output / f"{key}-{suffix}").write_bytes(data)
    rules = run(java + ["-tsvg", "-pipe"], (HERE / "document-rules.puml").read_bytes(), check=False)
    assert rules.returncode and b"UnsupportedOperationException" in rules.stderr
    for case in [*(f"emoji {block}" for block in ("26", "27", "1F3", "1F4", "1F5", "1F6", "1F9")),
                 "listopeniconic"]:
        source = f"@startuml\n{case}\n@enduml\n".encode()
        upstream = parsed(run(java + ["-tsvg", "-pipe"], source).stdout)
        native = parsed(run(cli + ["--format", "svg", "-"], source).stdout)
        assert any(e.get("fill") is not None for e in elements(upstream, "path"))
        assert len(elements(native, "image")) > (20 if case == "emoji 27" else 50)
    for codec in ("lossless", "alpha"):
        filename = f"chip-{codec}.webp"
        fixture = (HERE / "webp.puml").read_bytes().replace(b"chip.webp", filename.encode())
        reference = run(java + ["-tsvg", "-pipe"], fixture, check=False)
        assert reference.returncode and f"Cannot read: {filename}".encode() in reference.stderr
        native = run(cli + ["--format", "svg", "-"], fixture, check=False)
        assert native.returncode and b"Expected a simple static VP8 WebP snapshot" in native.stderr
    literal = wrapper("activity", "Above:\nstop\n:value\n\nBelow")
    reference = parsed(run(java + ["-tsvg", "-pipe"], literal).stdout)
    native = parsed(run(cli + ["--format", "svg", "-"], literal).stdout)
    for label in ("Above:", "stop", ":value", "Below"):
        assert content(reference, "text", label) is not None
        assert content(native, "title", label) is not None
    observed = appendix(java, cli)
    expected = HERE / "appendix-expected.json"
    if args.update_appendix:
        expected.write_text(json.dumps(observed, indent=2) + "\n")
    else:
        assert observed == json.loads(expected.read_text()), "Appendix oracle observations changed"
    print(f"{len(observed)} Java appendix observations verified, including 12 paired native render checks")
    print(f"{guide_variants(java, cli)} guide and text-context probes verified")


if __name__ == "__main__":
    main()
