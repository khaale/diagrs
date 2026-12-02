"""Compare authored style behavior through the native CLI and pinned PlantUML."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import io
import json
from pathlib import Path
import re
import subprocess
from xml.etree import ElementTree as ET

from PIL import Image

JAR_SHA256 = "7a3eacbccd08311f14b107b1254e179adc1f81fa8bd52bbaf563a37f00ea026f"
FIXTURES = Path(__file__).with_name("fixtures.puml")
SVG = "{http://www.w3.org/2000/svg}"
COLORS = ("#8b2071", "#246ac5", "#178051", "#8547a2", "#db4631", "#9d6723")


def run(command, source, status=0):
    result = subprocess.run(command, input=source, capture_output=True, timeout=60, check=False)
    assert result.returncode == status, (command, source, result.returncode, result.stderr)
    return result.stdout


def block(body):
    return f"@startuml\n{body}\n@enduml\n".encode()


def styles(node):
    entries = dict(part.split(":", 1) for part in node.get("style", "").split(";") if ":" in part)
    return node.attrib | entries


def stroke_shapes(document, color):
    return [
        (shape, css)
        for shape in document.iter()
        if (css := styles(shape)).get("stroke", "").lower() == color
    ]


def assert_ink(document, color, dash, width, solid_head=True):
    shapes = stroke_shapes(document, color)
    assert shapes, color
    patterns = [
        tuple(map(float, re.split(r"[, ]+", css["stroke-dasharray"])))
        for _, css in shapes if "stroke-dasharray" in css
    ]
    assert set(patterns) == ({dash} if dash else set()), (color, patterns, dash)
    assert any(float(css.get("stroke-width", 1)) == width for _, css in shapes), (color, width)
    if dash and solid_head:
        solid_stroke = any("stroke-dasharray" not in css for _, css in shapes)
        solid_fill = any(node.get("fill", "").lower() == color for node in document.iter())
        assert solid_stroke or solid_fill, (color, "head")


def assert_png(data, visible, hidden):
    image = Image.open(io.BytesIO(data)).convert("RGB")
    pixels = dict((rgb, count) for count, rgb in image.getcolors(image.width * image.height))
    for color in visible + hidden:
        rgb = tuple(bytes.fromhex(color[1:]))
        # Include antialiased edge pixels, whose channels interpolate toward white.
        count = sum(n for match, n in pixels.items() if max(abs(x - y) for x, y in zip(rgb, match)) < 45)
        assert (count >= 3) == (color in visible), (color, count)


class Check:
    def __init__(self, binary, java, jar):
        self.binary = str(binary)
        self.java = [java, "-Djava.awt.headless=true", "-DPLANTUML_SECURITY_PROFILE=SANDBOX",
                     "-jar", str(jar), "-pipe", "-nometadata", "-tsvg"]
        self.cli = [self.binary, "plantuml", "-pipe", "-nometadata"]

    def svgs(self, source):
        return [ET.fromstring(run(command, source)) for command in [self.java, self.cli + ["-tsvg"]]]

    def png(self, source):
        return run(self.cli + ["-tpng"], source)

    def inspect(self, source, view):
        return json.loads(run(
            [self.binary, "inspect", "--notation", "plantuml", "--schema-version", "2",
             "--view", view, "-"], source,
        ))["blocks"]

    def structural_strokes(self, family, declaration):
        a, b, c, d, e, f = COLORS
        edges = [
            f"A -[plain,{a}]-> B",
            f"B -[dashed,{b}]-> C",
            f"C -[dotted,{c},thickness=4]-> D",
            f"D <-[bold,{d}]- E",
            f"E -[hidden,{e}]-> F",
        ]
        if family != "state":
            edges.append(f"F ..> X {f}")
        declarations = [
            f"{'actor' if family == 'use-case' and name in 'ACEX' else declaration} {name}"
            for name in "ABCDEFX"
        ]
        source = block("\n".join(declarations + edges))
        for svg in self.svgs(source):
            assert_ink(svg, a, None, 1)
            assert_ink(svg, b, (7, 7), 1)
            assert_ink(svg, c, (1, 3), 4)
            assert_ink(svg, d, None, 2)
            assert not stroke_shapes(svg, e)
            if family != "state":
                assert_ink(svg, f, (7, 7), 1)
        assert_png(self.png(source), COLORS[:4] + (() if family == "state" else (f,)), (e,))
        ast, = self.inspect(source, "ast")
        model, = self.inspect(source, "model")
        assert ast["completeness"] == model["completeness"] == "complete", (family, ast, model)
        authored = {node["text"]: node for node in ast["data"]["nodes"]}
        for edge in edges:
            span = authored[edge]["origin"]["authored"]
            assert source[span["start"]:span["end"]].decode() == edge
        facts = model["data"]
        facts = facts.get("payload", facts)
        items = facts["states" if family == "state" else "elements"]
        edges_facts = facts["transitions" if family == "state" else "relations"]
        names = {item.get("id", index): item["name"] for index, item in enumerate(items)}
        destinations = [("A", "B"), ("B", "C"), ("C", "D"), ("E", "D"), ("E", "F")]
        if family != "state":
            destinations.append(("F", "X"))
        for relation, expected in zip(edges_facts, destinations, strict=True):
            ends = [relation[key] for key in ("from", "to")]
            ends = [end.get("id") if isinstance(end, dict) else end for end in ends]
            assert tuple(names[end] for end in ends) == expected, (family, relation, expected)

    def punctuation(self, first, second, description):
        a, b, c = COLORS[:3]
        tail = f"B ~~> C {c}\n" if description else ""
        source = block(f"{first} A\n{second} B\n{first} C\n"
                       f"A ==> B #line:{a[1:]}\n"
                       f"A --> B {b};line.dashed\n" + tail)
        for svg in self.svgs(source):
            assert_ink(svg, a, None, 2 if description else 1)
            assert_ink(svg, b, (7, 7), 1)
            if description:
                assert_ink(svg, c, (1, 3), 1)
        assert_png(self.png(source), COLORS[:3 if description else 2], ())

    def optional_heads(self):
        a, b, c = COLORS[:3]
        source = block(f"""component A
component B
component C
component D
A --[{a},dashed] B
B <--[{b},dotted]C
C --[{c},hidden] D""")
        for svg in self.svgs(source):
            assert_ink(svg, a, (7, 7), 1, solid_head=False)
            assert len(stroke_shapes(svg, a)) == 1
            assert_ink(svg, b, (1, 3), 1)
            assert not stroke_shapes(svg, c)
        ast, = self.inspect(source, "ast")
        heads = [node["syntax"]["heads"] for node in ast["data"]["nodes"]
                 if node["syntax"]["kind"] == "relation"]
        assert heads == ["none", "left", "none"], heads

    def ordered_modifiers(self):
        for modifiers, dash, width in [
            ("bold,dashed", (7, 7), 1), ("dashed,bold", None, 2),
            ("thickness=4,dotted", (1, 3), 1), ("dotted,thickness=4", (1, 3), 4),
        ]:
            source = block(f"class A\nclass B\nA -[{modifiers},{COLORS[0]}]-> B")
            for svg in self.svgs(source):
                assert_ink(svg, COLORS[0], dash, width)

    def state_terminals(self):
        for modifier in ["", "-[hidden]"]:
            source = block(f"B {modifier}-> [*] {COLORS[0]}")
            for svg in self.svgs(source):
                assert not stroke_shapes(svg, COLORS[0])
                assert any(node.get("fill", "").lower() == COLORS[0] for node in svg.iter())
            model, = self.inspect(source, "model")
            assert model["family"] == "diagrs.state"
            assert model["data"]["transitions"][0]["to"]["kind"] == "final"
        source = block(f"""state A
state B
A <-[{COLORS[1]},dotted]- B {COLORS[0]}""")
        for svg in self.svgs(source):
            assert not stroke_shapes(svg, COLORS[0])
            assert any(node.get("fill", "").lower() == COLORS[0] for node in svg.iter())
            assert_ink(svg, COLORS[1], (1, 3), 1)
        assert_png(self.png(source), COLORS[:2], ())

    def sequence_strokes(self):
        a, b, c, d, e, f = COLORS
        source = block(f"""participant Crane
participant Dolly
Crane -[{a}]> Dolly : solid
Crane -[{b},dashed]-> Dolly : dashed
Dolly <-[{c},dotted]- Crane : dotted
Crane -[{d},bold]> Dolly : unchanged bold
Crane -[{e},hidden]-> Dolly : invisible
Dolly -[{f}]--> Crane : hyphens""")
        for svg in self.svgs(source):
            for color, dash in [(a, None), (b, (2, 2)), (c, (2, 2)), (d, None), (f, (2, 2))]:
                assert_ink(svg, color, dash, 1)
            assert not stroke_shapes(svg, e)
            assert not any(e.text == "invisible" for e in svg.iter())
        assert_png(self.png(source), COLORS[:4] + (f,), (e,))
        model, = self.inspect(source, "model")
        events = model["data"]["events"]
        assert [event["fact"]["label"] for event in events][-2:] == ["invisible", "hyphens"]

    def activity_strokes(self):
        a, b, c, d, e, _ = COLORS
        source = block(f"""start
:Start work;
-[{a}]->;
:Next;
-[{b},dashed]->;
:Continue;
-[{c},dotted]->;
:Review;
-[{d},bold]->;
:Finish;
-[{e},hidden]->;
:Close;
stop""")
        for svg in self.svgs(source):
            assert_ink(svg, a, None, 1)
            assert_ink(svg, b, (7, 7), 1.5)
            assert_ink(svg, c, (1, 3), 1.5)
            assert_ink(svg, d, None, 2)
            assert not stroke_shapes(svg, e)
        assert_png(self.png(source), COLORS[:4], (e,))
        legacy = block(f'(*) -[{c},dotted,thickness=4]-> "Measure"\n--> (*)')
        for svg in self.svgs(legacy):
            assert_ink(svg, c, (1, 3), 4)
        assert_png(self.png(legacy), (c,), ())

        periods = block('(*) ..> "Start work"\n--> (*)')
        for svg in self.svgs(periods):
            assert (1, 3) in [
                tuple(map(float, re.split(r"[, ]+", css["stroke-dasharray"])))
                for node in svg.iter() if "stroke-dasharray" in (css := styles(node))
            ]
        styled = block(f"""skinparam ArrowColor {a}
skinparam backgroundColor #f6e8d2
start
:Begin;
:Finish;
stop""")
        for svg in self.svgs(styled):
            assert_ink(svg, a, None, 1)

    def family_selectors(self):
        for kind in ("node", "usecase"):
            source = block(f"""<style>
componentDiagram {{
  {kind} {{
    BackgroundColor {COLORS[0]}
  }}
}}
</style>
{kind} A""")
            for svg in self.svgs(source):
                assert any(node.get("fill", "").lower() == COLORS[0] for node in svg.iter())

    def timing_strokes(self):
        a, b = COLORS[:2]
        source = block(f"""<style>
timingDiagram {{
  arrow {{
    LineColor {a}
    LineStyle 6-3
    LineThickness 3
  }}
}}
</style>
robust "Crane" as A
concise "Dolly" as B
@0
A is idle
B is off
A -> B : cascade
@10
A -[{b},dotted,thickness=4]> B : inline color""")
        for svg in self.svgs(source):
            assert_ink(svg, a, (6, 3), 3, solid_head=False)
            assert_ink(svg, b, (6, 3), 3, solid_head=False)
        assert_png(self.png(source), (a, b), ())

    def geometry(self):
        colored = COLORS[0]
        template = """left to right direction
component Source as A
component Target as B
A -[{style},%s]-> B""" % colored
        rasters = [Image.open(io.BytesIO(self.png(block(template.format(style=style))))).convert("RGB")
                   for style in ["plain", "dashed", "dotted", "hidden"]]
        rgb = tuple(bytes.fromhex(colored[1:]))
        counts = [
            sum(count for count, pixel in image.getcolors(image.width * image.height)
                if max(abs(a - b) for a, b in zip(pixel, rgb)) < 45)
            for image in rasters
        ]
        assert counts[0] > counts[1] > counts[2] > counts[3] == 0, counts
        hidden = block(template.format(style="hidden"))
        for svg in self.svgs(hidden):
            assert not stroke_shapes(svg, colored)
            parents = {child: node for node in svg.iter() for child in node}
            positions = {}
            for node in svg.iter():
                if node.text not in {"Source", "Target"}:
                    continue
                if node.tag == SVG + "text":
                    x, y = float(node.get("x")), float(node.get("y"))
                elif node.tag == SVG + "title":
                    offset = parents[parents[node]].get("transform")
                    x, y = map(float, offset.removeprefix("translate(").removesuffix(")").split())
                else:
                    continue
                positions[node.text] = (x, y)
            assert positions["Source"][0] < positions["Target"][0], positions
            assert abs(positions["Source"][1] - positions["Target"][1]) < 2, positions

        frame = block('skinparam packageStyle frame\npackage Outer {\ncomponent Inner\n}')
        oracle, candidate = self.svgs(frame)
        outer = next(e for e in oracle.iter(SVG + "rect") if e.get("fill") == "none")
        assert outer.get("rx") == outer.get("ry") == "2.5"
        inner = next(e for e in oracle.iter(SVG + "rect") if e.get("fill") == "#F1F1F1")
        ox, oy, ow, oh = (float(outer.get(key)) for key in ["x", "y", "width", "height"])
        ix, iy, iw, ih = (float(inner.get(key)) for key in ["x", "y", "width", "height"])
        assert ox < ix < ix + iw < ox + ow and oy < iy < iy + ih < oy + oh
        outlines = [e.get("d") for e in candidate.iter(SVG + "path") if e.get("fill") == "none"]
        assert len(outlines) == 2 and outlines[0].endswith(" Z"), outlines
        assert outlines[0].count(" Q") == 4, outlines
        numbers = list(map(float, re.findall(r"-?\d+(?:\.\d+)?", outlines[0])))
        xs, ys = numbers[::2], numbers[1::2]
        body = next(e for e in candidate.iter(SVG + "rect") if e.get("stroke") != "#ffffff")
        ix, iy, iw, ih = (float(body.get(key)) for key in ["x", "y", "width", "height"])
        assert min(xs) < ix < ix + iw < max(xs) and min(ys) < iy < iy + ih < max(ys)

    def skinparams(self):
        for keyword, pattern in [("dotted", (1, 1)), ("dashed", (7, 7)), ("bold", None)]:
            source = block(f"""skinparam ArrowColor {COLORS[0]}
skinparam ArrowThickness 5
skinparam ArrowStyle {keyword}
component A
component B
A --> B""")
            for svg in self.svgs(source):
                assert_ink(svg, COLORS[0], pattern, 5)
        for declaration in ("component", "class", "state"):
            source = block(f"""skinparam ArrowThickness 5
skinparam ArrowStyle dotted
<style>
arrow {{
  LineThickness 8
}}
</style>
{declaration} A
{declaration} B
{declaration} C
A -[dashed,{COLORS[0]}]-> B
B -[dotted,thickness=4,{COLORS[1]}]-> C""")
            for svg in self.svgs(source):
                assert_ink(svg, COLORS[0], (7, 7), 5)
                assert_ink(svg, COLORS[1], (1, 3), 4)
        for option, content in [
            ("wrapWidth", 'component "several words wrap together" as A'),
            ("maxMessageSize", "participant A\nparticipant B\nA -> B: several words wrap together"),
        ]:
            for svg in self.svgs(block(f"skinparam {option} 70\n{content}")):
                labels = [node.text for node in svg.iter() if node.tag in (SVG + "text", SVG + "title")]
                assert [line for line in labels if line in {"several", "words", "wrap", "together"}] == [
                    "several", "words", "wrap", "together"
                ], labels

    def cascade(self):
        first, sequence, component = [
            block(match) for match in re.findall(r"@startuml\n(.*?)\n@enduml", FIXTURES.read_text(), re.S)
        ]
        for svg in self.svgs(first):
            fill = {shape.get("fill", "").lower() for shape in svg.iter()}
            assert {"#334455", "#aabbcc", "#123456", "#463580"} <= fill, fill
            assert stroke_shapes(svg, "#abcdef") and stroke_shapes(svg, "#287869")
            assert not stroke_shapes(svg, "#567890")
            labels = [node.text for node in svg.iter() if node.tag in (SVG + "text", SVG + "title")]
            assert ["several", "words", "wrap", "together"] == [
                line for line in labels if line in {"several", "words", "wrap", "together"}
            ], labels
        assert_png(self.png(first), ("#334455", "#aabbcc"), ())
        for source, fills in [(sequence, ("#c2f0ff", "#c9ffc9", "#add8e6", "#ffb6c1")),
                              (component, ("#c2f0ff", "#c9ffc9"))]:
            for svg in self.svgs(source):
                assert set(fills) <= {shape.get("fill", "").lower() for shape in svg.iter()}
            assert_png(self.png(source), fills, ())

    def negatives(self):
        cases = [
            "participant A\nparticipant B\nA -[plain]-> B",
            "participant A\nparticipant B\nA -[thickness=4]-> B",
            "participant A\nparticipant B\nA ..> B",
            "state A\nstate B\nA ..> B",
            "start\n:Begin;\n-[thickness=4]->;\n:End;\nstop",
        ]
        for case in cases:
            source = block(case)
            run(self.java, source, 200)
            result = run(self.cli + ["-tsvg"], source + block("component Sibling"), 200)
            docs = re.findall(rb"<svg\b.*?</svg>", result, re.S)
            assert 1 <= len(docs) <= 2 and b"Sibling" in docs[-1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--diagrs", required=True, type=Path)
    parser.add_argument("--jar", required=True, type=Path)
    parser.add_argument("--java", default="java")
    args = parser.parse_args()
    assert hashlib.sha256(args.jar.read_bytes()).hexdigest() == JAR_SHA256
    check = Check(args.diagrs.resolve(), args.java, args.jar.resolve())
    structural = [("component", "component"), ("class", "class"), ("object", "object"),
                  ("deployment", "node"), ("use-case", "usecase"), ("state", "state")]
    with ThreadPoolExecutor(max_workers=4) as pool:
        list(pool.map(lambda test: check.structural_strokes(*test), structural))
    for first, second, description in [
        ("component", "component", True), ("class", "class", False), ("object", "object", False),
        ("node", "node", True), ("actor", "usecase", True),
    ]:
        check.punctuation(first, second, description)
    check.optional_heads()
    check.ordered_modifiers()
    check.state_terminals()
    check.sequence_strokes()
    check.activity_strokes()
    check.timing_strokes()
    check.family_selectors()
    check.cascade()
    check.skinparams()
    check.geometry()
    check.negatives()
    print("Pinned PlantUML style, SVG, PNG and inspection observations passed")


if __name__ == "__main__":
    main()
