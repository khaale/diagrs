#!/usr/bin/env python3
"""Replay the pinned Creole inventory and render both sides of the gallery."""
import argparse
import concurrent.futures
import hashlib
import json
from pathlib import Path
import subprocess
from xml.etree import ElementTree as ET

HERE = Path(__file__).resolve().parent
ORACLE_SHA = "7a3eacbccd08311f14b107b1254e179adc1f81fa8bd52bbaf563a37f00ea026f"
NAMESPACE = {"s": "http://www.w3.org/2000/svg"}
XLINK = "{http://www.w3.org/1999/xlink}href"
CASES = ("mixed", "component", "legacy", "document", "multiline", "tables")


def run(argv, source, check=True):
    return subprocess.run(argv, cwd=HERE, input=source, capture_output=True, timeout=30, check=check)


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


def verify_diagrs(name, doc):
    wanted = {
        "mixed": ["Bold", "italic", "strike", "wave", "large", "__guide__", "next"],
        "component": ["Release guide", "Gateway", "Item", "Evidence", "Guide", "Nested", "Reviewed"],
        "legacy": ["Label", "under", "strike", "wave", "normal", "prefix **open suffix", "bold //crossed"],
        "document": ["Release notes", "Small print", "service", "Creole", "Item", "Child"],
        "multiline": ["Overview", "First", "Nested", "Section", "Sent"],
        "tables": ["Debit", "Credit", "Total", "Difference"],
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


def appendix(java):
    contexts = ["activity", "class", "component", "deployment", "use-case", "gantt",
                "object", "mindmap", "nwdiag", "note", "sequence", "state", "wbs"]
    payloads = {
        "list": "* Marker One\n** Marker Inner\n*** Marker Third Level\n# Marker Two\n## Marker Ordered Child",
        "rule": "Above\n----\n====\n____\n....\n..Rule Title..\n==Double Title==\n--Single Title--\nBelow",
    }

    def observe(case):
        context, feature = case
        raw = run(java + ["-tsvg", "-pipe"], wrapper(context, payloads[feature]), check=False)
        if raw.returncode:
            return f"{context}/{feature}", {"status": "oracle-error"}
        svg = parsed(raw.stdout)
        texts = [" ".join((e.text or "").split()) for e in elements(svg, "text")]
        return f"{context}/{feature}", {
            "status": "accepted",
            "marker_text": [text for text in texts if text.startswith("Marker ") or text.endswith("Title")],
            "bold_markers": [e.text.strip() for e in elements(svg, "text")
                             if (e.text or "").strip().startswith("Marker ") and e.get("font-weight") == "bold"],
        }

    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        return dict(pool.map(observe, ((context, feature) for feature in payloads for context in contexts)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--java", default="java")
    parser.add_argument("--jar", required=True, type=Path)
    parser.add_argument("--diagrs", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--update-appendix", action="store_true")
    args = parser.parse_args()
    args.output = args.output.resolve()
    args.output.mkdir(parents=True, exist_ok=True)
    assert hashlib.sha256(args.jar.read_bytes()).hexdigest() == ORACLE_SHA, "Unexpected oracle JAR"
    java = [args.java, "-Djava.awt.headless=true", "-jar", str(args.jar.resolve())]
    cli = [str(args.diagrs.resolve()), "render", "--notation", "plantuml", "--allow-local", str(HERE)]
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
    for case in ["emoji 26", "listopeniconic"]:
        source = f"@startuml\n{case}\n@enduml\n".encode()
        upstream = parsed(run(java + ["-tsvg", "-pipe"], source).stdout)
        native = parsed(run(cli + ["--format", "svg", "-"], source).stdout)
        assert any(e.get("fill") is not None for e in elements(upstream, "path"))
        assert len(elements(native, "image")) > 50
    for context in ("component", "note", "sequence"):
        source = wrapper(context, "* Marker One\n** Marker Inner\n..Rule Title..")
        result = parsed(run(cli + ["--format", "svg", "-"], source).stdout)
        assert content(result, "title", "Marker Inner") is not None
        assert content(result, "title", "Rule Title") is not None
    observed = appendix(java)
    expected = HERE / "appendix-expected.json"
    if args.update_appendix:
        expected.write_text(json.dumps(observed, indent=2) + "\n")
    else:
        assert observed == json.loads(expected.read_text()), "Appendix oracle observations changed"
    print(f"{len(observed)} appendix contexts verified against the pinned Java JAR")


if __name__ == "__main__":
    main()
