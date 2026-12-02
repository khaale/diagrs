"""Probe package enclosures and remaining host styles through the pinned oracle."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import re
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageChops

from check import Check, JAR_SHA256, SVG, assert_png, block, run, stroke_shapes, styles


def package(check, family, shape):
    source = block(f"""skinparam packageStyle {shape}
package Enclosure {{
  {family} Child
}}""")
    oracle, native = check.svgs(source)
    java_titles = {e.text for e in oracle.iter(SVG + "text")}
    native_titles = {e.text for e in native.iter(SVG + "title")}
    assert "Child" in java_titles & native_titles, (family, shape)
    if shape in {"agent", "storage", "component1", "component2", "artifact"}:
        assert "Enclosure" not in java_titles | native_titles, (family, shape)
    else:
        enclosure, = (e for e in oracle.iter() if e.get("class") == "cluster")
        contours = [e.get("d") for e in native.iter(SVG + "path") if e.get("fill") == "none"]
        assert "Enclosure" in java_titles & native_titles, (family, shape)
        assert contours and contours[0].endswith(" Z"), (family, shape, contours)
        outlines = {
            "folder": ("path", "line"), "frame": ("rect", "path"),
            "rectangle": ("rect",), "rect": ("rect",), "node": ("polygon", "line", "line", "line"),
            "cloud": ("path",), "database": ("path", "path"), "card": ("rect", "line"),
            "invalid": ("path", "line"),
        }[shape]
        assert tuple(e.tag.removeprefix(SVG) for e in enclosure if e.tag != SVG + "text") == outlines
        assert len(contours) >= (2 if shape == "node" else len(outlines)), (family, shape, contours)
        if shape == "node":
            assert contours[1].count(" L") == 3
        if shape == "cloud":
            assert contours[0].count(" Q") >= 8
        if shape == "database":
            assert contours[0].count(" C") >= 4
        if shape in {"frame", "card", "rectangle", "rect"}:
            assert contours[0].count(" Q") == 4
        pixels = check.png(source)
        assert pixels.startswith(b"\x89PNG\r\n\x1a\n")
    model, = check.inspect(source, "model")
    data = model["data"]
    facts = data.get("payload", data)
    child, = (e for e in facts["elements"] if e["name"] == "Child")
    if family == "class":
        parent, = (e for e in facts["packages"] if e["name"] == "Enclosure")
        assert {"classifier": child["id"], "package": parent["id"]} in facts["membership"]
    else:
        parent, = (e for e in facts["elements"] if e["name"] == "Enclosure")
        assert child["parent"] == parent["id"], (family, shape)


def heads(check):
    shaft, head, override = "#a86329", "#922585", "#268260"
    for family in ("component", "class", "state"):
        source = block(f"""<style>
arrow {{
  HeadColor {head}
  LineColor {shaft}
}}
</style>
{family} A
{family} B
{family} C
A --> B
B -[{override}]-> C""")
        for svg in check.svgs(source):
            assert stroke_shapes(svg, shaft)
            assert stroke_shapes(svg, head)
            assert stroke_shapes(svg, override)


    activity = block(f"""<style>
arrow {{
  HeadColor {head}
  LineColor {shaft}
}}
</style>
start
:Relay;
stop""")
    for svg in check.svgs(activity):
        assert stroke_shapes(svg, shaft)
        assert any(e.get("fill", "").lower() == head for e in svg.iter())


def styled(role, content, settings):
    return block(f"<style>\n{role} {{\n{settings}\n}}\n</style>\n{content}")


def surface_size(svg, ink):
    shape = next(e for e in svg.iter() if e.get("fill", "").lower() == ink)
    if shape.tag == SVG + "rect":
        return float(shape.get("width")), float(shape.get("height"))
    assert shape.tag == SVG + "path"
    coords = [(float(x), float(y)) for x, y in re.findall(
        r"[MLQ]\s*(-?[\d.]+)[, ]+(-?[\d.]+)", shape.get("d")
    )]
    x, y = zip(*coords)
    return max(x) - min(x), max(y) - min(y)


def decoration(check):
    ink = "#bc88d1"
    background = f"BackGroundColor {ink}"
    for role, content in (
        ("rectangle", "rectangle Signal"),
        ("participant", "participant Signal <<audit>>"),
        ("class", "class Signal"),
        ("object", "object Signal"),
        ("state", "state Signal"),
        ("note", "component A\nnote right of A: Signal"),
        ("activity", "start\n:Signal;\nstop"),
    ):
        before = styled(role, content, background)
        after = styled(role, content, background + "\nShadowing 6")
        for baseline, shadowed in zip(check.svgs(before), check.svgs(after)):
            assert not list(baseline.iter(SVG + "filter")), role
            assert list(shadowed.iter(SVG + "filter")), role
        assert_png(check.png(after), (ink,), ())
        for raster in [lambda text: run([*check.java[:-1], "-tpng"], text), check.png]:
            flat = Image.open(BytesIO(raster(before))).convert("RGB")
            shaded = Image.open(BytesIO(raster(after))).convert("RGB")
            assert flat.tobytes() != shaded.tobytes(), role
    for name, enabled in (("false", False), ("no", False), ("true", True), ("yes", True)):
        source = block(f"skinparam shadowing {name}\nrectangle Signal")
        for svg in check.svgs(source):
            assert bool(list(svg.iter(SVG + "filter"))) == enabled
    for svg in check.svgs(styled("rectangle", "rectangle Signal", "Shadowing false")):
        assert list(svg.iter(SVG + "filter"))
    flat = styled("rectangle", "rectangle Signal", background + "\nShadowing 0")
    deep = styled("rectangle", "rectangle Signal", background + "\nShadowing 80")
    for raster in [lambda text: run([*check.java[:-1], "-tpng"], text), check.png]:
        unshadowed = Image.open(BytesIO(raster(flat))).convert("RGB")
        shadowed = Image.open(BytesIO(raster(deep))).convert("RGB")
        assert shadowed.width > unshadowed.width and shadowed.height > unshadowed.height
        shadow_region = shadowed.crop((unshadowed.width, unshadowed.height,
                                      shadowed.width, shadowed.height))
        assert any(max(rgb) < 225 for _, rgb in shadow_region.getcolors(
            shadow_region.width * shadow_region.height
        ))
    for role, content in (("rectangle", "rectangle Signal"), ("participant", "participant Signal")):
        for svg in check.svgs(styled(role, content, background + "\nDiagonalCorner 8")):
            matches = [e for e in svg.iter() if e.get("fill", "").lower() == ink]
            assert matches and all(e.tag == SVG + "path" and e.get("d").count("L") >= 7 for e in matches), role
    participant = "participant Signal <<audit>>"
    shown = styled("participant", participant, background + "\nShowStereotype true ")
    suppressed = styled("participant", participant, background + "\nShowStereotype false")
    for baseline, hidden in zip(check.svgs(shown), check.svgs(suppressed)):
        assert "«audit»" in "".join(baseline.itertext())
        assert "«audit»" not in "".join(hidden.itertext())
        assert "Signal" in "".join(hidden.itertext())
    assert check.inspect(shown, "model")[0]["data"] == check.inspect(suppressed, "model")[0]["data"]


def backgrounds(check):
    first, last = "#bc88d1", "#815529"
    transparent = block("skinparam BackgroundColor transparent\nrectangle Relay")
    java_png = [*check.java[:-1], "-tpng"]
    for raster in [lambda text: run(java_png, text), check.png]:
        image = Image.open(BytesIO(raster(transparent))).convert("RGBA")
        assert image.getpixel((1, 1))[3] == 0
    for sep, expected in {
        "-": (0, 100), "|": (100, 0), "/": (100, 100), "\\": (100, -100),
    }.items():
        value = f"{first}{sep}{last}"
        for source in (
            block(f"skinparam BackgroundColor {value}\nrectangle Relay"),
            styled("rectangle", "rectangle Relay", f"BackGroundColor {value}"),
        ):
            for svg in check.svgs(source):
                gradient, = svg.iter(SVG + "linearGradient")
                delta = tuple(int(gradient.get(f"{axis}2")[:-1]) - int(gradient.get(f"{axis}1")[:-1])
                              for axis in ("x", "y"))
                assert delta == expected, (sep, delta)
                assert [e.get("stop-color").lower() for e in gradient] == [first, last]
            assert_png(check.png(source), (first, last), ())


def measurements(check):
    ink = "#bc88d1"
    background = f"BackGroundColor {ink}"
    action = "start\n:Signal;\nstop"
    before = styled("activity", action, background)
    after = styled("activity", action, background + "\nPadding 19 10 8 20\nMinimumWidth 180")
    for baseline, padded in zip(check.svgs(before), check.svgs(after)):
        assert surface_size(padded, ink)[0] == 180
        assert surface_size(padded, ink)[1] > surface_size(baseline, ink)[1]
    for role, command in (
        ("title", "title Signal"), ("caption", "caption Signal"),
        ("legend", "legend\nSignal\nendlegend"),
    ):
        content = command + "\ncomponent A"
        before = styled(role, content, background + "\nPadding 4")
        after = styled(role, content, background + "\nPadding 4 11 8 20\nMargin 3 19 2 7")
        for baseline, spaced in zip(check.svgs(before), check.svgs(after)):
            w, h = surface_size(baseline, ink)
            x, y = surface_size(spaced, ink)
            assert abs((x - w) - 23) < 0.02 and abs((y - h) - 4) < 0.02, role
        assert_png(check.png(after), (ink,), ())


def hyperlink(check, role, content):
    ink = "#9516ac"
    bare = f"""<style>
{role} {{
  HyperLinkColor {ink}
}}
</style>
{content}"""
    source = block(bare.replace(f"HyperLinkColor {ink}", f"""HyperLinkColor {ink}
  HyperlinkUnderlineThickness 3
  HyperlinkUnderlineStyle 6-3"""))
    oracle, native = check.svgs(source)
    assert any(e.get("fill", "").lower() == ink and e.get("text-decoration") == "underline"
               for e in oracle.iter(SVG + "text")), role
    anchor, = (e for e in native.iter(SVG + "a")
               if "https://example.test" in (e.get("href"), e.get("{http://www.w3.org/1999/xlink}href")))
    assert any(e.get("fill") == ink for e in anchor.iter()), role
    line, = stroke_shapes(native, ink)
    assert line[1]["stroke-width"] == "3" and line[1]["stroke-dasharray"] == "6 3"
    assert_png(check.png(source), (ink,), ())
    java = [*check.java[:-1], "-tpng"]
    for raster in [lambda text: run(java, text), check.png]:
        default = Image.open(BytesIO(raster(block(bare)))).convert("RGB")
        styled = Image.open(BytesIO(raster(source))).convert("RGB")
        assert default.size == styled.size
        assert ImageChops.difference(default, styled).getbbox() is not None, role



def label_text_paint(svg):
    labels = {}
    def visit(node, inherited):
        color = node.get("fill", inherited)
        if node.tag in {SVG + "title", SVG + "text"}:
            labels[node.text] = color.lower()
        for child in node:
            visit(child, color)
    visit(svg, "")
    return labels


def typed_bands(check):
    title, body, header, line = "#a86329", "#922585", "#bc88d1", "#177442"
    definition = "class Relay {\nvalue: Nat\nping()\n}"
    legacy = block(f"""skinparam classAttributeFontColor {body}
skinparam classFontColor {title}
{definition}""")
    for svg in check.svgs(legacy):
        labels = label_text_paint(svg)
        assert labels["Relay"] == title, labels
        assert {paint for name, paint in labels.items() if name and
                (name.startswith("value") or name.startswith("ping"))} == {body}
    modern = styled("class", definition, f"""FontColor {body}
LineColor {line}
LineThickness 3
header {{
  FontColor {title}
  BackGroundColor {header}
}}""")
    for svg in check.svgs(modern):
        assert label_text_paint(svg)["Relay"] == title
        assert any(e.get("fill", "").lower() == header for e in svg.iter())
        separators = [(node, style) for node, style in stroke_shapes(svg, line) if
                      node.tag == SVG + "line" or node.get("d", "").count(" L") == 1]
        assert len(separators) >= 2
        assert all(float(style["stroke-width"]) == 3 for _, style in separators)
    assert_png(check.png(modern), (header, title, body, line), ())
    for source in (legacy, modern):
        inline = source.replace(b"class Relay {", b"class Relay #text:1188aa {")
        for svg in check.svgs(inline):
            labels = label_text_paint(svg)
            assert labels["Relay"] == "#1188aa", labels
            assert {paint for name, paint in labels.items() if name and
                    (name.startswith("value") or name.startswith("ping"))} == {"#1188aa"}
    gradient = styled("class", definition, f"""BackGroundColor {header}
header {{
  BackGroundColor {header}-#0011ff
}}""")
    for svg in check.svgs(gradient):
        assert any([e.get("stop-color").lower() for e in ramp] == [header, "#0011ff"]
                   for ramp in svg.iter(SVG + "linearGradient"))
    obj = block(f"""skinparam objectFontColor {title}
skinparam objectAttributeFontColor {body}
object Relay {{
  value = Nat
}}""")
    for svg in check.svgs(obj):
        labels = label_text_paint(svg)
        assert labels["Relay"] == body and labels["value = Nat"] == body


def aligned_labels(check):
    def starts(svg):
        out = {}
        for node in svg.iter(SVG + "text"):
            if node.text in {"longer signal", "small"}:
                out[node.text] = float(node.get("x"))
        def outlines(node, x):
            shift = re.match(r"translate\((-?[\d.]+)", node.get("transform", ""))
            if shift:
                x += float(shift.group(1))
            title = node.find(SVG + "title")
            path = node.find(SVG + "path")
            if path is not None and title is not None and title.text in {"longer signal", "small"}:
                coords = re.findall(r"[MLQC]\s*(-?[\d.]+)[, ]+-?[\d.]+", path.get("d"))
                out[title.text] = x + min(map(float, coords))
            for child in node:
                outlines(child, x)
        outlines(svg, 0)
        return out
    for role, command in (
        ("activity", "start\n:longer signal\\nsmall;\nstop"),
        ("participant", r'participant "longer signal\nsmall" as A'),
    ):
        for before, after in (
            (styled(role, command, "HorizontalAlignment left"), styled(role, command, "HorizontalAlignment right")),
            (block("skinparam defaultTextAlignment left\n" + command),
             block("skinparam defaultTextAlignment right\n" + command)),
        ):
            for baseline, aligned in zip(check.svgs(before), check.svgs(after)):
                x, y = starts(baseline), starts(aligned)
                assert abs(x["small"] - x["longer signal"]) < 3, (role, x)
                assert y["small"] > y["longer signal"] + 10, (role, y)

    legacy = "skinparam defaultTextAlignment left"
    for role, command in (
        ("activity", "start\n:longer signal\\nsmall;\nstop"),
        ("participant", 'participant "longer signal\\nsmall" as A'),
    ):
        modern = f"<style>\n{role} {{\nHorizontalAlignment right\n}}\n</style>"
        for rules, right_aligned in (
            ([legacy, modern], role == "participant"),
            ([modern, legacy], False),
        ):
            for svg in check.svgs(block("\n".join([*rules, command]))):
                starts_at = starts(svg)
                shift = abs(starts_at["small"] - starts_at["longer signal"])
                assert (shift > 10 if right_aligned else shift < 3), (role, shift)

    participant = 'participant "longer signal\\nsmall" as A'
    explicit = styled("participant", participant, "HorizontalAlignment left")
    ignored = styled("participant", participant, "HorizontalAlignment left\nDefaultTextAlignment right")
    for baseline, candidate in zip(check.svgs(explicit), check.svgs(ignored)):
        assert starts(baseline) == starts(candidate)

    classifier = 'class "longer signal\\nsmall" as A'
    left = block("skinparam defaultTextAlignment left\n" + classifier)
    right = block("skinparam defaultTextAlignment right\n" + classifier)
    for baseline, aligned in zip(check.svgs(left), check.svgs(right)):
        assert starts(baseline) == starts(aligned)


def extra_connectors(check):
    first, second, third = "#a86329", "#922585", "#177442"
    token = f"-[{first};{second},dotted;{third},thickness=3]->"
    for left, right in (("component", "component"), ("artifact", "artifact"), ("actor", "usecase")):
        source = block(f"{left} A\n{right} B\nA {token} B")
        for svg in check.svgs(source):
            assert all(stroke_shapes(svg, color) for color in (first, second, third))
            assert any("stroke-dasharray" not in style for _, style in stroke_shapes(svg, first))
            for color in (second, third):
                shaft, = stroke_shapes(svg, color)
                assert re.split(r"[, ]+", shaft[1]["stroke-dasharray"]) == ["1", "3"]
                assert float(shaft[1]["stroke-width"]) == 3
        image = Image.open(BytesIO(check.png(source))).convert("RGB")
        pixels = [rgb for _, rgb in image.getcolors(image.width * image.height)]
        for color in (first, second, third):
            ink = bytes.fromhex(color[1:])
            assert any(max(abs(a - b) for a, b in zip(rgb, ink)) < 45 for rgb in pixels), (left, color)
        assert token in str(check.inspect(source, "ast"))
    for family in ("class", "state"):
        source = block(f"{family} A\n{family} B\nA {token} B")
        run(check.java, source, status=200)
        run(check.cli + ["-tsvg"], source, status=200)
    for family in ("component", "class", "state"):
        source = block(f"{family} A\n{family} B\nA -[single,node,{first}]-> B")
        for svg in check.svgs(source):
            assert stroke_shapes(svg, first)

    source = "component A\ncomponent B\ncomponent C\nA --> B"
    absent = block(source)
    ranked = block(source + "\nA --> C")
    norank = block(source + f"\nA -[norank,{third}]-> C")
    def visual_y(svg, label):
        for text in svg.iter(SVG + "text"):
            if text.text == label:
                return float(text.get("y"))
        def find(node, y):
            match = re.match(r"translate\(-?[\d.]+ (-?[\d.]+)\)", node.get("transform", ""))
            if match:
                y += float(match.group(1))
            title = node.find(SVG + "title")
            if title is not None and title.text == label and node.find(SVG + "path") is not None:
                return y
            return next((found for child in node if (found := find(child, y)) is not None), None)
        return find(svg, 0)
    for without, ordinary, unranked in zip(check.svgs(absent), check.svgs(ranked), check.svgs(norank)):
        gap = lambda svg: visual_y(svg, "C") - visual_y(svg, "A")
        assert abs(gap(unranked) - gap(without)) < 3
        assert abs(gap(ordinary) - gap(unranked)) > 20
        assert stroke_shapes(unranked, third)
    assert_png(check.png(norank), (third,), ())


def unranked_detour(check):
    ink = "#ff0088"
    source = "component A\ncomponent B\ncomponent C\nA --> B\nB --> C"
    def cards(svg):
        return [tuple(float(e.get(key)) for key in ("x", "y", "width", "height"))
                for e in svg.iter(SVG + "rect") if float(e.get("width")) > 20
                and float(e.get("height")) > 20 and e.get("stroke") != e.get("fill")]
    for orient in ("", "left to right direction\n"):
        ordinary = block(orient + source)
        detour = block(orient + source + f"\nA -[norank,{ink}]-> C : unranked label")
        oracle, native = check.svgs(detour)
        assert any(e.text == "unranked label" for e in oracle.iter(SVG + "text"))
        assert "unranked label" in label_text_paint(native)
        assert cards(native) == cards(check.svgs(ordinary)[1])
        _, (left, top, w, h), _ = cards(native)
        shafts = [e.get("d") for e, _ in stroke_shapes(native, ink)]
        shaft = max(shafts, key=lambda d: d.count("L"))
        first_subpath = shaft.split("M")[1]
        points = [(float(x), float(y)) for x, y in re.findall(
            r"(?:^|L)\s*(-?[\d.]+) (-?[\d.]+)", first_subpath
        )]
        assert len(points) >= 4
        for (x1, y1), (x2, y2) in zip(points, points[1:]):
            if x1 == x2 and left < x1 < left + w:
                assert max(y1, y2) <= top or min(y1, y2) >= top + h
            elif y1 == y2 and top < y1 < top + h:
                assert max(x1, x2) <= left or min(x1, x2) >= left + w


def translucent_canvas(check):
    color = (168, 99, 41)
    source = block("skinparam BackgroundColor #a8632980\nrectangle Relay")
    java, native = check.svgs(source)
    assert "#a8632980" in java.get("style").lower()
    fill, = (e for e in native.iter() if e.get("fill") == "#a86329" and "fill-opacity" in e.attrib)
    assert round(float(fill.get("fill-opacity")) * 255) == 128
    for data in (run([*check.java[:-1], "-tpng"], source), check.png(source)):
        pixel = Image.open(BytesIO(data)).convert("RGBA").getpixel((1, 1))
        assert abs(pixel[3] - 128) <= 1 and max(abs(a - b) for a, b in zip(pixel, color)) <= 1, pixel


def activity_parallel(check):
    colors = ("#e13612", "#a71ad1", "#15a427")
    ordinary = block("start\n:Relay;\nstop")
    original, = check.inspect(ordinary, "model")
    for styles in (
        ("", ",dotted", ""),
        (",bold", ",bold", ",bold"),
        (",hidden", ",dotted", ""),
        (",hidden", ",hidden", ",hidden"),
    ):
        token = "-[" + ";".join(color + style for color, style in zip(colors, styles)) + "]->"
        source = block(f"start\n{token}\n:Relay;\nstop")
        for svg in check.svgs(source):
            for color, style in zip(colors, styles):
                shafts = stroke_shapes(svg, color)
                head = any(e.get("fill", "").lower() == color for e in svg.iter())
                assert bool(shafts) == head == (style != ",hidden"), (token, color)
                if style == ",bold":
                    assert any(float(attrs.get("stroke-width", 1)) == 2 for _, attrs in shafts)
                if style == ",dotted":
                    assert any(re.split(r"[, ]+", attrs["stroke-dasharray"]) == ["1", "3"]
                               and float(attrs["stroke-width"]) == 3 for _, attrs in shafts)
        model, = check.inspect(source, "model")
        def flows(block_):
            data = block_["data"]
            return [(flow["from"], flow["to"]) for flow in data.get("payload", data)["flows"]]
        assert flows(original) == flows(model)
        assert token in str(check.inspect(source, "ast"))
        visible = tuple(color for color, style in zip(colors, styles) if style != ",hidden")
        hidden = tuple(color for color, style in zip(colors, styles) if style == ",hidden")
        assert_png(check.png(source), visible, hidden)

    for colors in (("#e13612",), ("#e13612", "#a71ad1")):
        hidden = ";".join(color + ",hidden" for color in colors)
        source = block(f"start\n-[{hidden}]-> label on hidden flow;\n:Relay;\nstop")
        for svg in check.svgs(source):
            assert "label on hidden flow" in label_text_paint(svg)
            assert all(not stroke_shapes(svg, color) for color in colors)


def compound_activity_tracks(check):
    colors = ("#e13612", "#a71ad1", "#15a427")
    token = f"-[{colors[0]};{colors[1]},dotted;{colors[2]}]->"
    commands = """start
if (Gate) then (yes)
{enter_left}
:Left path;
{leave_left}
else (no)
{enter_right}
:Right path;
endif
stop"""

    def track(svg, color):
        shafts = [(e, attrs) for e, attrs in stroke_shapes(svg, color)
                  if e.tag in {SVG + "line", SVG + "path"}]
        if shafts[0][0].tag == SVG + "line":
            points = [[float(e.get(key)) for key in ("x1", "y1", "x2", "y2")] for e, _ in shafts]
            assert all(a[2:] == b[:2] for a, b in zip(points, points[1:]))
            first, last = points[0][:2], points[-1][2:]
        else:
            (e, _), = shafts
            points = [(float(x), float(y)) for x, y in re.findall(
                r"[ML]\s*(-?[\d.]+)[, ]+(-?[\d.]+)", e.get("d"))]
            assert len(points) >= 3, points
            assert all((a == c) != (b == d) for (a, b), (c, d) in zip(points, points[1:]))
            first, last = points[0], points[-1]
        assert any(e.get("fill", "").lower() == color for e in svg.iter())
        return first, last, shafts[0][1]

    # The outer tracks trade sides through left turns. The final head follows
    # the last segment, and every track retains its authored pattern.
    for field, axes in {
        "enter_left": ((0, 1, -1), (1, 0, -1)),
        "enter_right": ((0, 1, -1), (1, 0, 1)),
        "leave_left": ((0, 0, 1), (1, 1, -1)),
    }.items():
        body = commands.format(**{
            key: token if key == field else ""
            for key in ("enter_left", "enter_right", "leave_left")
        })
        gaps = (0, 4, 18) if field == "enter_left" else (0, 4)
        for gap in gaps:
            source = block(f"skinparam ColorArrowSeparationSpace {gap}\n{body}")
            for svg in check.svgs(source):
                paths = [track(svg, color) for color in colors]
                for end, axis, sign in axes:
                    positions = [path[end][axis] for path in paths]
                    assert all(abs((b - a) * sign - (2 + gap)) < 0.1
                               for a, b in zip(positions, positions[1:])), positions
                assert re.split(r"[, ]+", paths[1][2]["stroke-dasharray"]) == ["1", "3"]
            assert_png(check.png(source), colors, ())

    # Through the southeast join, the renderer draws the red track last.
    dotted = f"-[{colors[0]},dotted;{colors[1]};{colors[2]},dotted]->"
    source = block(commands.format(enter_left="", enter_right="", leave_left=dotted))
    for svg in check.svgs(source):
        assert float(track(svg, colors[0])[2]["stroke-width"]) == 2
        assert float(track(svg, colors[2])[2]["stroke-width"]) == 3

    labeled = commands.format(enter_left=token + " Track text;", enter_right="", leave_left="")
    oracle, native = check.svgs(block(f"skinparam ColorArrowSeparationSpace 12\n{labeled}"))
    assert "Track text" in label_text_paint(oracle)
    ends = [track(native, color)[1][0] for color in colors]
    group = next(e for e in native.iter() if e.get("transform") and
                 "Track text" in [title.text for title in e.iter(SVG + "title")])
    start = float(re.match(r"translate\((-?[\d.]+)", group.get("transform")).group(1))
    assert start > max(ends), (start, ends)

    # Native tracks retain the terminal direction when wide spacing exceeds a short elbow.
    body = commands.format(enter_left=token, enter_right="", leave_left="")
    _, native = check.svgs(block(f"skinparam ColorArrowSeparationSpace 64\n{body}"))
    for color in colors:
        head, = (e for e in native.iter(SVG + "path") if e.get("fill") == color)
        vertices = [float(y) for y in re.findall(r"[ML][^ ]+ (-?[\d.]+)", head.get("d"))]
        assert len(vertices) == 3 and vertices[1] > max(vertices[0], vertices[2]), (color, vertices)


def transparent_heads(check):
    shaft, override = "#a86329", "#268260"
    arrow = f"LineColor {shaft}\nHeadColor transparent"
    for role in ("component", "class", "state"):
        diagram = f"{role} A\n{role} B\n{role} C\nA --> B\nB -[{override}]-> C"
        for svg in check.svgs(styled("arrow", diagram, arrow)):
            assert stroke_shapes(svg, shaft)
            assert stroke_shapes(svg, override)
            assert not any(e.get("fill", "").lower() == shaft for e in svg.iter())
            assert all(e.get("d", "").count("M") <= 1 for e, _ in stroke_shapes(svg, shaft))
    activity = styled("arrow", "start\n:Relay;\nstop", arrow + "\nLineThickness 3")
    for svg in check.svgs(activity):
        assert len(stroke_shapes(svg, shaft)) == 2
        assert not any(e.get("fill", "").lower() == shaft for e in svg.iter())
    assert_png(check.png(activity), (shaft,), ())


def port_decoration(check):
    color = "#a86329"
    definition = "component Relay {\nportin Signal\n}"
    modern = styled("port", definition, f"LineColor {color}\nLineThickness 4\nLineStyle 7-7")
    for svg in check.svgs(modern):
        port, = stroke_shapes(svg, color)
        assert float(port[1]["stroke-width"]) == 1.5 and "stroke-dasharray" not in port[1]
    legacy = block(f"skinparam PortBorderColor {color}\nskinparam PortBorderThickness 4\n{definition}")
    for svg in check.svgs(legacy):
        assert not stroke_shapes(svg, color)


def host_geometry(check):
    fill, line = "#bc88d1", "#815529"
    action = "start\n:Relay;\nstop"
    source = styled("start", action,
                    f"BackGroundColor {fill}\nLineColor {line}\nLineThickness 4\nShadowing 6")
    for svg in check.svgs(source):
        marker, = stroke_shapes(svg, line)
        assert marker[0].get("fill").lower() == fill
        assert float(marker[1]["stroke-width"]) == 4
        assert list(svg.iter(SVG + "filter"))
    for setting in (f"skinparam ActivityStartColor {fill}",
                    f"skinparam activity {{\nStartColor {fill}\n}}"):
        for svg in check.svgs(block(f"{setting}\n{action}")):
            assert any(e.get("fill", "").lower() == fill for e in svg.iter())

    for svg in check.svgs(styled("start", action, "BackGroundColor transparent\nLineStyle 4-2")):
        candidates = [e for e in svg.iter() if e.get("fill") in {"none", "transparent"} and
                      "4" in (e.get("stroke-dasharray", "") + e.get("style", ""))]
        assert any(e.tag == SVG + "ellipse" or e.get("d", "").count(" C") == 4 for e in candidates)

    clear_outline = styled("start", action, f"BackGroundColor {fill}\nLineColor transparent")
    for svg in check.svgs(clear_outline):
        marker = next(e for e in svg.iter() if e.get("fill", "").lower() == fill)
        assert marker.get("stroke") in {None, "none"} and "stroke:#" not in marker.get("style", "")

    for role, label in (("title", "title Signal"), ("caption", "caption Signal")):
        source = styled(role, label + "\ncomponent Relay", f"BackGroundColor {fill}\nRoundCorner 14")
        oracle, native = check.svgs(source)
        assert any(e.get("fill", "").lower() == fill and e.get("rx") == "7"
                   for e in oracle.iter(SVG + "rect"))
        assert any(e.get("fill", "").lower() == fill and e.get("d").count(" Q") == 4
                   for e in native.iter(SVG + "path"))

    use_case = "actor A\nrectangle System {\nusecase B\n}\nA --> B"
    source = styled("rectangle", use_case, f"BackGroundColor {fill}\nDiagonalCorner 8")
    for svg in check.svgs(source):
        assert any(e.get("fill", "").lower() == fill and e.get("d").count("L") >= 7
                   for e in svg.iter(SVG + "path"))


def terminal_and_corner_styles(check):
    line, fill = "#815529", "#bc88d1"
    for role in ("stop", "end"):
        activity = "start\n:Relay;\n" + role
        source = styled(role, activity, f"BackGroundColor {fill}\nLineColor {line}\nLineThickness 3\nShadowing 6")
        oracle, native = check.svgs(source)
        for svg in (oracle, native):
            shapes = stroke_shapes(svg, line)
            assert any(float(attrs["stroke-width"]) == 3 for _, attrs in shapes)
            assert list(svg.iter(SVG + "filter"))
        if role == "stop":
            assert all(any(e.get("fill", "").lower() == fill for e in svg.iter()) for svg in (oracle, native))
        else:
            assert sum(e.tag == SVG + "line" for e, _ in stroke_shapes(oracle, line)) == 2
            assert any(e.get("d", "").count("M") == 2 for e, _ in stroke_shapes(native, line))
        legacy = block(f"skinparam Activity{role.title()}Color {line}\n{activity}")
        assert all(stroke_shapes(svg, line) for svg in check.svgs(legacy))

    transparent = styled("stop", "start\n:Relay;\nstop", "BackGroundColor transparent")
    for svg in check.svgs(transparent):
        outlines = [e for e in svg.iter() if e.get("fill") in {"none", "transparent"}
                    and (e.tag == SVG + "ellipse" or e.get("d", "").count(" C") == 4)
                    and (e.get("stroke", "none") != "none" or "stroke:#" in e.get("style", ""))]
        assert len(outlines) == 2

    content = "skinparam packageStyle rectangle\npackage Enclosure {\nclass Child\n}"
    oracle, native = check.svgs(styled("package", content, "RoundCorner 0"))
    cluster, = (e for e in oracle.iter() if e.get("class") == "cluster")
    outline, = cluster.iter(SVG + "rect")
    assert float(outline.get("rx", "0")) == 0
    outline = next(e for e in native.iter(SVG + "path") if e.get("fill") == "none")
    corners = re.findall(r"Q\s*(-?[\d.]+) (-?[\d.]+) (-?[\d.]+) (-?[\d.]+)", outline.get("d"))
    assert len(corners) == 4 and all((x1, y1) == (x2, y2) for x1, y1, x2, y2 in corners)


def spaced_activity_tracks(check):
    colors = ("#e13612", "#a71ad1", "#15a427")
    source = block("skinparam ColorArrowSeparationSpace 4\nstart\n"
                   f"-[{colors[0]};{colors[1]},dotted;{colors[2]}]->\n:Relay;\nstop")
    for svg in check.svgs(source):
        positions = []
        for color in colors:
            shaft = next((e, attrs) for e, attrs in stroke_shapes(svg, color)
                         if e.get("fill", "none") == "none")
            e, attrs = shaft
            positions.append(float(e.get("x1")) if e.tag == SVG + "line"
                             else float(e.get("d").split()[0].removeprefix("M")))
            if color == colors[1]:
                assert float(attrs["stroke-width"]) == 1.5
        assert abs(positions[1] - positions[0] - 6) < 0.02
        assert abs(positions[2] - positions[1] - 6) < 0.02

    large = source.replace(b"SeparationSpace 4", b"SeparationSpace 64")
    assert_png(check.png(large), colors, ())
    assert_png(run([*check.java[:-1], "-tpng"], large), colors, ())


def surface_opacity(check):
    color = "#bc88d1"
    opaque = bytes.fromhex(color[1:])
    java_png = [*check.java[:-1], "-tpng"]
    for role, contents in (
        ("component", "component Relay"),
        ("rectangle", "rectangle Relay"),
        ("participant", "participant Relay"),
        ("class", "class Relay"),
        ("object", "object Relay"),
        ("state", "state Relay"),
        ("activity", "start\n:Relay;\nstop"),
        ("note", "component Relay\nnote right of Relay : Remark"),
    ):
        source = styled(role, "skinparam BackgroundColor transparent\n" + contents,
                        f"BackGroundColor {color}80")
        for svg in check.svgs(source):
            matches = [e for e in svg.iter() if e.get("fill", "").lower() == color]
            assert matches and all(round(float(e.get("fill-opacity")) * 255) == 128
                                   for e in matches), role
        for data in (run(java_png, source), check.png(source)):
            image = Image.open(BytesIO(data)).convert("RGBA")
            assert any(n > 5 and abs(pixel[3] - 128) <= 1
                       and max(abs(a - b) for a, b in zip(pixel, opaque)) < 4
                       for n, pixel in image.getcolors(image.width * image.height)), role

    override = styled("note", "component Relay\nnote right of Relay #008811 : Remark",
                      f"BackGroundColor {color}80")
    for svg in check.svgs(override):
        opaque_notes = [e for e in svg.iter() if e.get("fill", "").lower() == "#008811"]
        assert opaque_notes and all(float(e.get("fill-opacity", "1")) == 1 for e in opaque_notes)

    gradient = styled("rectangle", "skinparam BackgroundColor transparent\nrectangle Relay",
                      f"BackGroundColor {color}80|#81552980")
    reference, native = check.svgs(gradient)
    for svg in (reference, native):
        stops, = svg.iter(SVG + "linearGradient")
        assert [e.get("stop-color").lower() for e in stops] == [color, "#815529"]
    assert all(e.get("stop-opacity") is None for e in reference.iter(SVG + "stop"))
    assert all(round(float(e.get("stop-opacity")) * 255) == 128 for e in native.iter(SVG + "stop"))
    for data in (run(java_png, gradient), check.png(gradient)):
        image = Image.open(BytesIO(data)).convert("RGBA")
        assert sum(count for count, (_, _, _, alpha) in image.getcolors(image.width * image.height)
                   if abs(alpha - 128) <= 1) > 40


def wrap_strategies(check):
    label = "Red Blue Gold Lime Cyan"
    content = f'component "{label}" as A'
    def lines(svg):
        return [e.text for e in svg.iter() if e.tag in {SVG + "text", SVG + "title"}
                and e.text and set(e.text.split()) <= set(label.split())]
    unsigned = styled("component", content, "MaximumWidth 45")
    signed = styled("component", content, "MaximumWidth -45")
    fractional = styled("component", content, "MaximumWidth 45.5")
    for first, second, whole in zip(check.svgs(unsigned), check.svgs(signed), check.svgs(fractional)):
        assert len(lines(first)) > 1 and lines(first) == lines(second)
        assert lines(whole) == [label]


def sequence_decoration(check):
    line, fill, ink, inline = "#815529", "#bc88d1", "#2534ff", "#008811"
    body = "participant A\nparticipant B\nA -> B : Signal"
    style = f"LineColor {line}\nLineThickness 4\nLineStyle 6-2"
    source = styled("lifeline", body, style)
    for svg in check.svgs(source):
        shafts = stroke_shapes(svg, line)
        assert len(shafts) == 2
        for _, attrs in shafts:
            assert float(attrs["stroke-width"]) == 4
            assert re.split(r"[, ]+", attrs["stroke-dasharray"]) == ["6", "2"]
    assert_png(check.png(source), (line,), ())
    legacy_lifeline = block(f"skinparam SequenceLifeLineBorderColor {line}\n{body}")
    assert all(len(stroke_shapes(svg, line)) == 2 for svg in check.svgs(legacy_lifeline))

    delay = body + "\n... Pause ...\nB -> A"
    delayed = styled("delay", delay, f"{style}\nFontColor {ink}\nFontSize 18")
    for svg in check.svgs(delayed):
        assert label_text_paint(svg)["Pause"] == ink
        assert any(float(attrs["stroke-width"]) == 4 and
                   re.split(r"[, ]+", attrs["stroke-dasharray"]) == ["6", "2"]
                   for _, attrs in stroke_shapes(svg, line))
    legacy_delay = block(f"skinparam SequenceDelayFontColor {ink}\n{delay}")
    assert all(label_text_paint(svg)["Pause"] == ink for svg in check.svgs(legacy_delay))

    default_patterns = styled("lifeline", delay, f"LineColor {line}\nLineThickness 4")
    for svg in check.svgs(default_patterns):
        patterns = {tuple(re.split(r"[, ]+", attrs["stroke-dasharray"]))
                    for _, attrs in stroke_shapes(svg, line)}
        assert patterns == {("5", "5"), ("1", "4")}

    activation = "participant A\nparticipant B\nA -> B\nactivate B\nB --> A\ndeactivate B"
    source = styled("activationBox", activation, style + f"\nBackGroundColor {fill}\nShadowing 6")
    for svg in check.svgs(source):
        shapes = stroke_shapes(svg, line)
        assert shapes and all(float(attrs.get("stroke-width", "1")) == 1
                              and "stroke-dasharray" not in attrs for _, attrs in shapes)
        assert all(e.get("fill", "").lower() == fill for e, _ in shapes)
        assert list(svg.iter(SVG + "filter"))
    explicit = source.replace(b"activate B\n", f"activate B {inline}\n".encode(), 1)
    for svg in check.svgs(explicit):
        assert any(e.get("fill", "").lower() == inline for e, _ in stroke_shapes(svg, line))
    legacy_activation = block(f"skinparam SequenceLifeLineBackgroundColor {fill}\n{activation}")
    assert all(any(e.get("fill", "").lower() == fill for e in svg.iter())
               for svg in check.svgs(legacy_activation))

    box = "box \"Band\"\nparticipant A\nparticipant B\nend box\nA -> B : Signal"
    source = styled("box", box, style + f"\nBackGroundColor {fill}\nRoundCorner 14\nFontColor {ink}")
    for svg in check.svgs(source):
        outer, = stroke_shapes(svg, line)
        assert outer[0].get("fill").lower() == fill
        assert float(outer[1]["stroke-width"]) == 4
        assert re.split(r"[, ]+", outer[1]["stroke-dasharray"]) == ["6", "2"]
        assert label_text_paint(svg)["Band"] == ink
    assert_png(check.png(source), (fill, ink, line), ())

    fragment = "participant A\nparticipant B\nalt Ready\nA -> B\nelse Later\nB -> A\nend"
    tab = "#d4a445"
    source = block(f"""<style>
group {{
  BackGroundColor {fill}
  LineColor {line}
  LineThickness 4
  LineStyle 6-2
  RoundCorner 14
  Shadowing 6
  FontColor {ink}
}}
groupHeader {{
  BackGroundColor {tab}
  FontColor {inline}
}}
</style>
{fragment}""")
    for svg in check.svgs(source):
        assert any(e.get("fill", "").lower() == fill and float(attrs.get("stroke-width", "1")) == 4
                   for e, attrs in stroke_shapes(svg, line))
        assert list(svg.iter(SVG + "filter"))
        assert any(e.get("fill", "").lower() == tab for e in svg.iter())
        labels = label_text_paint(svg)
        assert labels["[Ready]"] == labels["[Later]"] == ink
        assert labels["alt"] == inline
    assert_png(check.png(source), (fill, line, ink, tab, inline), ())

    for rules in (
        f"skinparam SequenceGroupBackgroundColor {tab}\nskinparam SequenceGroupBorderColor {line}",
        f"skinparam sequenceGroup {{\nBackgroundColor {tab}\nBorderColor {line}\n}}",
    ):
        for svg in check.svgs(block(f"{rules}\n{fragment}")):
            panels = [e for e in svg.iter() if e.get("fill", "").lower() == tab]
            assert panels and all(e.tag == SVG + "path" for e in panels)
            shafts = stroke_shapes(svg, line)
            assert any(e.get("fill", "").lower() == tab for e, _ in shafts)
            assert any(e.tag == SVG + "rect" for e, _ in shafts)

    transparent = styled("group", fragment, "BackGroundColor transparent")
    native = check.svgs(transparent)[1]
    assert all(e.get("fill") != "#e7f0f9" for e in native.iter(SVG + "rect"))
    labels = label_text_paint(native)
    assert "[Ready]" in labels and "[Later]" in labels

    phrases = (
        ("box", box.replace("Band", "Blue Red Gold Lime"), "Blue Red Gold Lime"),
        ("group", fragment.replace("Ready", "Blue Red Gold Lime"), "[Blue Red Gold Lime]"),
        ("delay", delay.replace("Pause", "Blue Red Gold Lime"), "Blue Red Gold Lime"),
    )
    for role, contents, phrase in phrases:
        for svg in check.svgs(styled(role, contents, "MaximumWidth 30")):
            assert phrase in label_text_paint(svg)

    multiline = fragment.replace("Ready", "longer signal\\nsmall")
    left = styled("group", multiline, "HorizontalAlignment left")
    right = styled("group", multiline, "HorizontalAlignment right")
    for first, second in zip(check.svgs(left), check.svgs(right)):
        assert [(e.tag, e.attrib, e.text) for e in first.iter()] == [
            (e.tag, e.attrib, e.text) for e in second.iter()
        ]


def legacy_hyperlink_controls(check):
    content = "participant A\nparticipant B\nA -> B : [[https://example.test linked text]]"
    def source(setting):
        return block(setting + "\n" + content)
    control = source("' Alias control")
    for setting in ("HyperlinkUnderlineThickness 0", "HyperlinkUnderlineStyle 6-3"):
        for baseline, ignored in zip(check.svgs(control), check.svgs(source("skinparam " + setting))):
            assert [e.attrib for e in baseline.iter()] == [e.attrib for e in ignored.iter()]
    for value, expected in (("true", True), ("false", False)):
        oracle, native = check.svgs(source(f"skinparam HyperlinkUnderline {value}"))
        assert any(e.get("text-decoration") == "underline" for e in oracle.iter()) == expected
        assert bool(stroke_shapes(native, "#0000ff")) == expected


def sequence_message_alignment(check):
    command = r"""participant A
participant B
participant C
A -> B : Very wide column reservation message
B -> C : Very wide column reservation message
A -> B : Forward
A <- B : Reverse
A <-> B : Both
B -> A : Backward
C <-> A : Both reversed
A x- B : Cross forward
B x- A : Cross backward
[-> C : Left rail reservation using longer words
A ->] : Right rail reservation using longer words
[<- C : Left rail
A <-] : Right rail
A -> A : Short self
A -> B : Wider words for measurement\nTiny
A <- B ++ : Reverse request
return Reply
A <-> B ++ : Both-way request
return Both-way reply"""
    messages = ("Forward", "Reverse", "Both", "Backward", "Both reversed",
                "Cross forward", "Cross backward", "Left rail", "Right rail", "Reply", "Both-way reply")
    self_label = "Short self"
    labels = {*messages, "A", "B", "C", self_label, "Wider words for measurement", "Tiny"}

    def positions(svg, expected=labels):
        found = {e.text: float(e.get("x")) for e in svg.iter(SVG + "text") if e.text in expected}

        def outlines(node, x):
            shift = re.match(r"translate\((-?[\d.]+)", node.get("transform", ""))
            if shift:
                x += float(shift.group(1))
            title = node.find(SVG + "title")
            path = node.find(SVG + "path")
            if path is not None and title is not None and title.text in expected:
                coords = re.findall(r"[MLQC]\s*(-?[\d.]+)[, ]+-?[\d.]+", path.get("d"))
                found[title.text] = x + min(map(float, coords))
            for child in node:
                outlines(child, x)

        outlines(svg, 0)
        assert found.keys() == expected, found
        return found

    def modern(value):
        return f"<style>\narrow {{\nHorizontalAlignment {value}\n}}\n</style>"

    def probe(rules):
        return list(map(positions, check.svgs(block(f"{rules}\n{command}"))))

    placement = {mode: probe(modern(mode)) for mode in ("left", "center", "right")}
    for left, center, right in zip(*placement.values()):
        for message in messages:
            assert left[message] + 30 < center[message] < right[message] - 30, (message, left, center, right)
        assert left[self_label] == center[self_label] == right[self_label]
        assert left["Left rail"] < left["A"] + 25
        assert right["Left rail"] > right["B"] + 20
        assert left["A"] < left["Right rail"] < left["B"] - 20
        assert right["Right rail"] > right["C"] - 100
        assert abs(center["Both reversed"] - (left["Both reversed"] + right["Both reversed"]) / 2) < 8
        wide, short = "Wider words for measurement", "Tiny"
        assert abs(left[wide] - left[short]) < 3
        assert center[short] > center[wide] + 30
        assert right[short] - right[wide] > center[short] - center[wide] + 30

    for mode, expected in {
        "first": ("left", "left", "left", "right", "left", "left", "left", "right", "right", "right", "left"),
        "direction": ("left", "right", "center", "right", "center", "center", "center", "right", "right", "left", "center"),
        "reversedirection": ("right", "left", "center", "left", "center", "center", "center", "left", "left", "right", "center"),
    }.items():
        for engine, found in enumerate(probe(modern(mode))):
            for message, absolute in zip(messages, expected):
                assert found[message] == placement[absolute][engine][message], (mode, message, found)
            assert abs(found["Tiny"] - found["Wider words for measurement"]) < 3
    for alias in ("SequenceMessageAlignment right", "sequenceMessage {\nAlignment right\n}",
                  "sequence {\nMessageAlignment right\n}", "defaultTextAlignment right"):
        assert probe(f"skinparam {alias}") == placement["right"]
    default = probe("")
    for ignored in ("ArrowHorizontalAlignment", "SequenceArrowHorizontalAlignment",
                    "SequenceMessageTextAlignment"):
        assert probe(f"skinparam {ignored} right") == default
    assert probe("skinparam SequenceMessageAlignment left\n" + modern("right")) == placement["right"]
    assert probe(modern("right") + "\nskinparam SequenceMessageAlignment left") == placement["left"]
    assert probe(modern("right:right")) == placement["left"]

    # Alignment leaves model order and source associations intact.
    left = block(modern("left ") + "\n" + command)
    mode = block(modern("right") + "\n" + command)
    assert check.inspect(left, "model") == check.inspect(mode, "model")

    active = block("""<style>
arrow {
  HorizontalAlignment left
}
activationBox {
  BackGroundColor #bc88d1
}
</style>
participant A
participant B
B -> A ++ : start
A -> A ++
A -> A ++
A -> B : Clear overlay""")
    _, native = check.svgs(active)
    bars = [e for e in native.iter(SVG + "rect") if e.get("fill") == "#bc88d1"]
    start = positions(native, {"Clear overlay"})["Clear overlay"]
    assert len(bars) == 3 and start > max(float(bar.get("x")) + float(bar.get("width")) for bar in bars)


def timing_host_styles(check):
    command = """robust "Relay A" as A
concise "Relay B" as B
@0
A is low
B is off
@10
A is high
B is on
@20
A is low
B is off
A -> B : Signal"""
    robust, concise, grid, axis = "#815529", "#177442", "#146c81", "#a86329"
    fill, robust_text, concise_text, axis_text = "#bc88d1", "#972447", "#3b478f", "#860e80"
    colors = (robust, concise, grid, axis)
    scopes = {
        "robust": (robust, robust_text),
        "concise": (concise, concise_text),
        "timegrid": (grid, "#b03e97"),
        "timeline": (axis, axis_text),
    }

    def source(size):
        rules = "\n".join(f"""{role} {{
  LineColor {line}
  LineStyle 4-2
  LineThickness 3
  FontColor {font}
  FontSize {size}
  BackGroundColor {fill}
}}""" for role, (line, font) in scopes.items())
        return block(f"<style>\n{rules}\n</style>\n{command}")

    for normal, large in zip(check.svgs(source(12)), check.svgs(source(26))):
        for color in colors:
            shapes = stroke_shapes(large, color)
            assert shapes, color
            for _, css in shapes:
                pattern, width = ("3,5", 0.5) if color == grid else ("4,2", 3)
                assert re.split(r"[, ]+", css["stroke-dasharray"]) == pattern.split(",")
                assert float(css["stroke-width"]) == width
        assert any(shape.get("fill", "").lower() == fill for shape, _ in stroke_shapes(large, concise))
        assert not any(shape.get("fill", "").lower() == fill for shape, _ in stroke_shapes(large, robust))
        metric = lambda svg: float(svg.get("height").removesuffix("px"))
        assert metric(large) > metric(normal) + 10
        labels = label_text_paint(large)
        for group, expected in ((("low", "high"), robust_text), (("off", "on"), concise_text),
                                (("0", "10", "20"), axis_text)):
            assert all(labels[label] == expected for label in group), labels
        assert labels["Relay A"] != robust_text
        assert labels["Relay B"] != concise_text
        assert "#b03e97" not in set(labels.values())
    assert_png(check.png(source(26)), (robust, concise, axis, fill, robust_text, concise_text, axis_text), ())

    # Diagram typography is inherited, and the frame uses the enclosing stroke.
    outer = styled("timingDiagram", command, f"LineColor {axis}\nLineThickness 3\nFontColor {axis_text}")
    for svg in check.svgs(outer):
        labels = label_text_paint(svg)
        assert all(labels[name] == axis_text for name in ("Relay A", "Relay B", "Signal", "20"))
        assert any(float(css["stroke-width"]) == 3 for _, css in stroke_shapes(svg, axis))

    # The unrelated lifeline selector has no effect on a Timing renderer.
    inert = styled("lifeline", command, f"FontColor {axis_text}\nLineColor {axis}")
    for svg in check.svgs(inert):
        assert axis_text not in label_text_paint(svg).values() and not stroke_shapes(svg, axis)

    for alias in (f"DefaultFontColor {axis_text}", f"default {{\nFontColor {axis_text}\n}}"):
        for svg in check.svgs(block(f"skinparam {alias}\n{command}")):
            labels = label_text_paint(svg)
            assert all(labels[text] == axis_text for text in ("Relay A", "low", "on", "20"))
    legacy = f"""skinparam RobustFontColor {axis_text}
skinparam concise {{
  BackGroundColor {fill}
}}
skinparam TimelineLineColor {axis}
skinparam timegrid {{
  LineColor {grid}
}}"""
    for svg in check.svgs(block(f"{legacy}\n{command}")):
        assert axis_text not in label_text_paint(svg).values()
        assert not stroke_shapes(svg, axis) and not stroke_shapes(svg, grid)
        assert not any(e.get("fill", "").lower() == fill for e in svg.iter())

    frame = """<style>
timingDiagram {
  LineColor #ce1284
  LineThickness 4
  timeline {
    LineColor #12842e
    LineThickness 2
  }
  timegrid {
    LineColor #146c81
  }
}
</style>"""
    for body in (command, 'robust "Relay A" as A'):
        source_with_frame = block(frame + "\n" + body)
        java, native = check.svgs(source_with_frame)
        for svg, data in zip((java, native), (
            run([*check.java[:-1], "-tpng"], source_with_frame), check.png(source_with_frame)
        )):
            assert "0" in label_text_paint(svg)
            assert stroke_shapes(svg, "#ce1284") and stroke_shapes(svg, "#146c81")
            image = Image.open(BytesIO(data)).convert("RGB")
            for shape, _ in stroke_shapes(svg, "#12842e"):
                if shape.tag == SVG + "line":
                    x1, y1, x2, y2 = (float(shape.get(key)) for key in ("x1", "y1", "x2", "y2"))
                else:
                    values = re.findall(r"[ML](-?[\d.]+)[, ]+(-?[\d.]+)", shape.get("d", ""))
                    if len(values) != 2:
                        continue
                    (x1, y1), (x2, y2) = (tuple(map(float, pair)) for pair in values)
                if abs(y2 - y1) < 0.1 and x2 - x1 > 20:
                    middle = (round((x1 + x2) / 2), round(y1))
                    assert any(max(abs(a - b) for a, b in zip(image.getpixel((x, y)), (18, 132, 46))) < 35
                               for x in range(middle[0] - 3, middle[0] + 4)
                               for y in range(middle[1] - 1, middle[1] + 2)), middle
                    break
            else:
                raise AssertionError("The styled Timing ruler did not paint a horizontal axis")
    empty, = check.inspect(block(frame + '\nrobust "Relay A" as A'), "model")
    assert empty["data"].get("payload", empty["data"])["events"] == []

    wrapping = command.replace("Relay A", "Relay with a long title").replace(
        "A is low", 'A is "A wide persistent status"').replace("B is off", 'B is "A wide concise value"')
    plain = check.svgs(block(wrapping))
    for role in ("robust", "concise", "timingDiagram"):
        for before, after in zip(plain, check.svgs(styled(role, wrapping, "MaximumWidth 23"))):
            assert (before.get("width"), before.get("height")) == (after.get("width"), after.get("height"))
            assert label_text_paint(before) == label_text_paint(after)

    # Equal-sized style changes leave model events, endpoints, ticks and origins intact.
    assert check.inspect(source(12), "model") == check.inspect(source(26), "model")

    denied, = check.inspect(block(command.replace(
        "Signal", "<img:https://example.test/mark.png>"
    )), "model")
    assert [diagnostic["kind"] for diagnostic in denied["diagnostics"]] == ["policy_denied"]



def transparent_outlines(check):
    ink, fill = "#815529", "#bc88d1"
    for role, command in (
        ("component", "component Relay"),
        ("rectangle", "rectangle Relay"),
        ("package", "package Relay {\ncomponent Inside\n}"),
        ("port", "component Relay {\nportin Input\n}"),
        ("class", "class Relay {\n + field\n}"),
        ("object", "object Relay {\nfield = value\n}"),
        ("usecase", "usecase Relay"),
        ("state", "state Relay"),
        ("activity", "start\n:Relay;\nstop"),
        ("participant", "participant Relay"),
        ("activationBox", "participant A\nparticipant B\nA -> B ++\nB --> A --"),
        ("note", "component Relay\nnote right of Relay : Remark"),
        ("title", "title Relay\ncomponent Input"),
        ("caption", "caption Relay\ncomponent Input"),
        ("legend", "legend\nRelay\nendlegend\ncomponent Input"),
    ):
        settings = f"BackGroundColor {fill}\nLineColor {ink}"
        opaque = styled(role, command, settings)
        clear = styled(role, command, settings + "\nLineColor transparent")
        for before, after in zip(check.svgs(opaque), check.svgs(clear)):
            assert stroke_shapes(before, ink), role
            assert not stroke_shapes(after, ink), role
            surfaces = [e for e in after.iter() if e.get("fill", "").lower() == fill]
            assert surfaces and all(styles(e).get("stroke") in {None, "none"} for e in surfaces), role
        assert_png(check.png(clear), (fill,), (ink,))

    source = styled("lifeline", "participant A\nparticipant B\nA -> B", f"LineColor {ink}")
    clear = styled("lifeline", "participant A\nparticipant B\nA -> B",
                   f"LineColor {ink}\nLineColor transparent")
    for before, after in zip(check.svgs(source), check.svgs(clear)):
        assert stroke_shapes(before, ink) and not stroke_shapes(after, ink)

    restore = styled("component", f"component Relay #back:{fill[1:]};line:{ink[1:]}",
                     "LineColor transparent")
    clear = styled("component", f"component Relay #back:{fill[1:]};line:transparent",
                   f"LineColor {ink}")
    for opaque, clear_shape in zip(check.svgs(restore), check.svgs(clear)):
        assert stroke_shapes(opaque, ink) and not stroke_shapes(clear_shape, ink)
        assert any(e.get("fill", "").lower() == fill for e in clear_shape.iter())

    note = styled("note", "component Relay\nnote right of Relay : Remark",
                  f"LineColor {ink}\nBackGroundColor {fill}\nLineThickness 3\nLineStyle 4-2")
    for svg in check.svgs(note):
        paths = [css for e, css in stroke_shapes(svg, ink) if e.tag == SVG + "path"]
        assert len(paths) >= 2
        assert all(float(css["stroke-width"]) == 3 and
                   re.split(r"[, ]+", css["stroke-dasharray"]) == ["4", "2"] for css in paths)

    note_body = f"""<style>
note {{
  LineColor {ink}
}}
</style>
component Relay
note right of Relay : Remark"""
    no_pattern = """skinparam NoteBorderStyle dashed
skinparam note {
  BorderStyle dotted
}
skinparam NoteLineStyle 4-2
skinparam NoteLineThickness 4"""
    for svg in check.svgs(block(f"{no_pattern}\n{note_body}")):
        strokes = [css for e, css in stroke_shapes(svg, ink) if e.tag == SVG + "path"]
        assert strokes and all("stroke-dasharray" not in css and
                               float(css.get("stroke-width", 1)) != 4 for css in strokes)
    for svg in check.svgs(block(f"skinparam NoteBorderThickness 4\n{note_body}")):
        assert any(float(css.get("stroke-width", 1)) == 4 for _, css in stroke_shapes(svg, ink))

    timing = 'robust "A" as A\nconcise "B" as B\n@0\nA is low\nB is off\n@10\nA is high\nB is on'
    for role in ("robust", "concise", "timeline", "timegrid"):
        before = styled(role, timing, f"BackGroundColor {fill}\nLineColor {ink}")
        clear = styled(role, timing, f"BackGroundColor {fill}\nLineColor {ink}\nLineColor transparent")
        for visible, invisible in zip(check.svgs(before), check.svgs(clear)):
            assert stroke_shapes(visible, ink) and not stroke_shapes(invisible, ink)
            if role == "concise":
                assert any(e.get("fill", "").lower() == fill and styles(e).get("stroke") in {None, "none"}
                           for e in invisible.iter())


def transparent_connectors(check):
    shaft, head, override = "#815529", "#bc88d1", "#177442"
    cases = {
        role: f"{role} A\n{role} B\n{role} C\nA --> B : Faint\nB -[{override}]-> C : Override"
        for role in ("component", "class", "object", "node", "state")
    }
    cases["usecase"] = f"actor A\nusecase B\nactor C\nA --> B : Faint\nB -[{override}]-> C : Override"
    cases["sequence"] = f"participant A\nparticipant B\nA -> B : Faint\nA -[{override}]-> B : Override"
    cases["activity"] = f"start\n:Ready;\n-> Faint;\n:Middle;\n-[{override}]-> Override;\n:Last;\nstop"
    cases["timing"] = (
        'robust "A" as A\nconcise "B" as B\n@0\nA is low\nB is off\nA -> B : Faint\n'
        f"@10\nA is high\nB is on\nA -[{override}]> B : Override"
    )
    def visible_strokes(svg):
        return sum(styles(element).get("stroke") not in {None, "none", "transparent"}
                   for element in svg.iter())

    for family, command in cases.items():
        before = styled("arrow", command, f"LineColor {shaft}    ")
        after = styled("arrow", command, "LineColor transparent")
        explicit = styled("arrow", command, f"LineColor transparent\nHeadColor {head}")
        for normal, clear, headed in zip(check.svgs(before), check.svgs(after), check.svgs(explicit)):
            assert stroke_shapes(normal, shaft), family
            assert visible_strokes(clear) < visible_strokes(normal), family
            for svg in (clear, headed):
                assert stroke_shapes(svg, override) and not stroke_shapes(svg, shaft), family
                assert {"Faint", "Override"} <= label_text_paint(svg).keys(), family
            assert bool(stroke_shapes(headed, head) or
                        any(e.get("fill", "").lower() == head for e in headed.iter())) == (
                            family not in {"sequence", "timing"}), family
        assert_png(check.png(after), (override,), (shaft,))
        assert check.inspect(before, "model") == check.inspect(after, "model"), family

    bundle = """skinparam ColorArrowSeparationSpace 12
start
if (Gate) then (yes)
-[dotted;bold;dashed]-> Track text;
:Left path;
else (no)
:Right path;
endif
stop"""

    def guard_position(svg):
        for text in svg.iter(SVG + "text"):
            if text.text == "Track text":
                return text.get("x"), text.get("y")
        group = next(e for e in svg.iter() if e.get("transform") and
                     "Track text" in [title.text for title in e.iter(SVG + "title")])
        return group.get("transform"), svg.get("viewBox")

    opaque = check.svgs(styled("arrow", bundle, f"LineColor {shaft}"))
    hidden = check.svgs(styled("arrow", bundle, "LineColor transparent"))
    assert [guard_position(svg) for svg in opaque] == [guard_position(svg) for svg in hidden]

    group_head = "#be6539"
    for tracks in ("dotted;bold;dashed", "#0a89fc;dotted;#ff7292"):
        body = f"start\n-[{tracks}]-> guard;\n:Ready;\nstop"
        for svg in check.svgs(styled("arrow", body, f"LineColor transparent\nHeadColor {group_head}")):
            assert sum(e.get("fill", "").lower() == group_head for e in svg.iter()) == 1
            for color in ("#0a89fc", "#ff7292"):
                assert bool(stroke_shapes(svg, color)) == (color in tracks)


def stroke_opacity(check):
    line = "#815529"
    head = "#96385c"
    java_png = [*check.java[:-1], "-tpng"]
    background = "skinparam BackgroundColor transparent\n"

    def alpha_ink(svg, color):
        result = []
        for element in svg.iter():
            css = styles(element)
            stroke = css.get("stroke", "").lower()
            if stroke.startswith(color):
                opacity = int(stroke[7:], 16) if len(stroke) == 9 else round(
                    255 * float(css.get("stroke-opacity", 1)))
                result.append((css, opacity))
        return result

    def pixels_are_translucent(source, color, opacity):
        rgb = tuple(bytes.fromhex(color[1:]))
        for data in (run(java_png, source), check.png(source)):
            image = Image.open(BytesIO(data)).convert("RGBA")
            assert any(n > 3 and abs(pixel[3] - opacity) <= 1
                       and max(abs(a - b) for a, b in zip(pixel, rgb)) < 4
                       for n, pixel in image.getcolors(image.width * image.height)), color

    for role, command in (
        ("rectangle", "rectangle Relay"),
        ("class", "class Relay {\n+ field\n}"),
        ("participant", "participant Relay"),
        ("activity", "start\n:Relay;\nstop"),
        ("note", "component Relay\nnote right of Relay : Remark"),
    ):
        source = styled(role, background + command, f"BackGroundColor transparent\nLineColor {line}80\nLineThickness 6")
        for svg in check.svgs(source):
            colored = alpha_ink(svg, line)
            assert colored and any(alpha == 128 and float(css["stroke-width"]) == 6
                                   for css, alpha in colored), role
        pixels_are_translucent(source, line, 128)

    source = styled("arrow", background + "component A\ncomponent B\nA --> B",
                    f"LineColor {line}80\nHeadColor {head}60\nLineThickness 6")
    for svg in check.svgs(source):
        assert {alpha for _, alpha in alpha_ink(svg, line)} == {128}
        assert {alpha for _, alpha in alpha_ink(svg, head)} == {96}
    pixels_are_translucent(source, line, 128)

    restored = styled("arrow", "A -[#815529]-> B", f"LineColor {line}80")
    for svg in check.svgs(restored):
        assert {alpha for _, alpha in alpha_ink(svg, line)} == {255}

    for command in (
        f"component A\ncomponent B\nA -[{line}80]-> B",
        f"class A\nclass B\nA -[{line}80]-> B",
        f"state A\nstate B\nA -[{line}80]-> B",
        f"participant A\nparticipant B\nA -[{line}80]-> B",
        f"start\n-[{line}80]->;\n:Relay;\nstop",
        f'robust "A" as A\nconcise "B" as B\n@0\nA is low\nB is off\nA -[{line}80]> B',
    ):
        source = block(command)
        for svg in check.svgs(source):
            assert {alpha for _, alpha in alpha_ink(svg, line)} == {128}, command
        opaque = block(command.replace(f"{line}80", f"{line}ff"))
        assert check.inspect(source, "model") == check.inspect(opaque, "model"), command


    replay = "A -> B : Open\nactivate B #Gold{border}\nB -> A -- : Done"
    for suffix, color, opacity in (("", head, 96), (f" {line}80", line, 128), (f" {line}", line, 255)):
        source = styled("activationBox", replay.format(border=suffix), f"LineColor {head}60")
        for svg in check.svgs(source):
            assert {alpha for _, alpha in alpha_ink(svg, color)} == {opacity}

    ports = """package Plaza {
  package Stage {
    component Sorter {
      portin Assign
      portout "Signal" as OUT
      port Health
      Assign --> OUT
    }
  }
}
package Remote {
  component Monitor as M
  M --> OUT
  M --> [Sink]
  [Sink] --> M
}
Sorter --> M"""
    _, native = check.svgs(styled("arrow", ports, f"LineColor {line}80"))
    junctions = [e for e in native.iter(SVG + "path") if e.get("fill") == line]
    assert junctions and all(round(float(e.get("fill-opacity", 1)) * 255) == 128
                             for e in junctions), junctions


def standalone_data_styles(check):
    paper, fill, border = "#eae4ba", "#bc88d1", "#815529"
    head, value, arrow, separator = "#972447", "#2a538c", "#177442", "#763291"
    body = '{"Key": "Signal", "Map": {"Count": 2}}'
    files = "/relay/alpha.txt\n/relay/beta.txt"

    def data(dialect, rules, body):
        return f"@start{dialect}\n{rules}\n{body}\n@end{dialect}\n".encode()

    def json_styles(size):
        rules = f"""<style>
root {{
  BackGroundColor {paper}
}}
jsonDiagram {{
  node {{
    BackGroundColor {fill}
    LineColor {border}
    LineThickness 3
    LineStyle 6-2
    RoundCorner 14
    FontColor {value}
    FontSize {size}
    header {{
      FontColor {head}
    }}
    separator {{
      LineColor {separator}
      LineThickness 2
      LineStyle 4-2
    }}
  }}
  arrow {{
    LineColor {arrow}
    LineThickness 4
    LineStyle 4-2
  }}
}}
</style>"""
        return data("json", rules, body)

    def labels(svg):
        return {key.strip('"'): paint for key, paint in label_text_paint(svg).items() if key}

    baseline = json_styles(12)
    styled_json = json_styles(24)
    for small, big in zip(check.svgs(baseline), check.svgs(styled_json)):
        paint = labels(big)
        assert all(paint[key] == head for key in ("Key", "Map", "Count")), paint
        assert paint["Signal"] == paint["2"] == value
        for color in (paper, fill):
            assert any(e.get("fill", "").lower() == color for e in big.iter())
        for color, width, dash in ((border, 3, ("6", "2")), (separator, 2, ("4", "2")),
                                   (arrow, 4, ("4", "2"))):
            assert stroke_shapes(big, color)
            assert all(float(css["stroke-width"]) == width
                       and tuple(re.split(r"[, ]+", css["stroke-dasharray"])) == dash
                       for _, css in stroke_shapes(big, color) if "stroke-dasharray" in css)
        assert any(e.get("fill", "").lower() == fill and
                   (e.get("rx") is not None or e.get("d", "").count(" Q") == 4)
                   for e in big.iter())
        assert float(big.get("height").removesuffix("px")) > float(small.get("height").removesuffix("px"))
    assert_png(check.png(styled_json), (paper, fill, border, head, arrow), ())
    assert check.inspect(baseline, "model") == check.inspect(styled_json, "model")

    def styled_files(size):
        rules = f"""<style>
root {{
  BackGroundColor {paper}
}}
filesDiagram {{
  BackGroundColor {fill}
  LineColor {border}
  FontColor {head}
  FontSize {size}
}}
</style>"""
        return data("files", rules, files)

    for small, big in zip(check.svgs(styled_files(12)), check.svgs(styled_files(24))):
        assert all(labels(big)[name] == head for name in ("relay", "alpha.txt", "beta.txt"))
        assert float(big.get("height").removesuffix("px")) > float(small.get("height").removesuffix("px"))
        assert any(e.get("fill", "").lower() == paper for e in big.iter())
        assert not any(e.get("fill", "").lower() == fill for e in big.iter())
        assert not stroke_shapes(big, border)
    raster = check.png(styled_files(24))
    assert_png(raster, (paper, head), ())
    image = Image.open(BytesIO(raster)).convert("RGB")
    palette = {color for _, color in image.getcolors(image.width * image.height)}
    assert all(tuple(bytes.fromhex(color[1:])) not in palette for color in (fill, border))
    assert check.inspect(styled_files(12), "model") == check.inspect(styled_files(24), "model")

    ignored = f"skinparam DefaultFontColor {head}\nskinparam BackgroundColor {fill}"
    for dialect, contents in (("json", body), ("files", files)):
        for svg in check.svgs(data(dialect, ignored, contents)):
            assert head not in labels(svg).values()
            assert not any(e.get("fill", "").lower() == fill for e in svg.iter())

    for dialect, contents, label in (("json", body, "Key"), ("files", files, "relay")):
        for scope, expected in (("element", True), ("document", False)):
            rules = f"<style>\n{scope} {{\nFontColor {head}\n}}\n</style>"
            for svg in check.svgs(data(dialect, rules, contents)):
                assert (labels(svg)[label] == head) == expected

    array_header = f"<style>\nheader {{\nFontColor {head}\n}}\n</style>"
    for svg in check.svgs(data("json", array_header, "[1,2,3]")):
        assert head not in labels(svg).values()

    routing = f"""<style>
arrow {{
  LineColor {arrow}
}}
separator {{
  LineColor {separator}
}}
</style>"""

    def orientations(element):
        if element.tag == SVG + "line":
            return ["horizontal" if element.get("y1") == element.get("y2") else "vertical"]
        points = re.findall(r"[ML](-?[\d.]+)[, ]+(-?[\d.]+)", element.get("d", ""))
        assert points and len(points) % 2 == 0, points
        return ["horizontal" if start[1] == end[1] else "vertical"
                for start, end in zip(points[::2], points[1::2])]

    for content, links, java_seams, native_seams in (
        ('{"Key":1,"Other":2}', 0, ["horizontal", "vertical", "vertical"], ["horizontal", "vertical"]),
        ("[1,2,3]", 0, ["horizontal", "horizontal"], ["horizontal", "horizontal"]),
        ('{"Key":{"Nested":1},"Other":2}', 1, ["horizontal", "vertical", "vertical", "vertical"],
         ["horizontal", "vertical", "vertical"]),
    ):
        for svg, seams in zip(check.svgs(data("json", routing, content)), (java_seams, native_seams)):
            assert sum(e.tag == SVG + "path" and e.get("fill") == "none"
                       for e, _ in stroke_shapes(svg, arrow)) == links
            assert sorted(part for e, _ in stroke_shapes(svg, separator) for part in orientations(e)) == seams

    key, scalar = "Very long member name", "a very long scalar value title"
    content = f'{{"{key}": "{scalar}"}}'
    def shown_on_one_line(svg, text):
        rows = {}
        for element in svg.iter(SVG + "text"):
            rows.setdefault(element.get("y"), []).append(
                (float(element.get("x")), element.text or "")
            )
        if rows:
            return any(text in " ".join(" ".join(part for _, part in sorted(row)).split())
                       for row in rows.values())
        return text in labels(svg)

    cases = {"node": (False, False), "header": (False, True)}
    for scope, expected in cases.items():
        def wrapped(width):
            return data("json", f"<style>\n{scope} {{\nMaximumWidth {width}\n}}\n</style>", content)
        for large, narrow in zip(check.svgs(wrapped(500)), check.svgs(wrapped(42))):
            assert all(shown_on_one_line(large, name) for name in (key, scalar))
            assert tuple(shown_on_one_line(narrow, name) for name in (key, scalar)) == expected
            assert float(narrow.get("height").removesuffix("px")) > float(large.get("height").removesuffix("px"))

    for contents in (
        '{"Key":1}\nskinparam DefaultFontColor red',
        '{\n"Key":1,\nskinparam DefaultFontColor red\n"Other":2\n}',
        "SKINPARAM DefaultFontColor red\n" + body,
    ):
        broken, sibling = check.inspect(data("json", "", contents) + block("component Sibling"), "model")
        assert broken["completeness"] != "complete"
        assert sibling["completeness"] == "complete"

    invalid = data("json", "<style>\nnode {\nFontSize\n}\n</style>", body)
    partial, sibling = check.inspect(invalid + block("component Sibling"), "model")
    assert partial["completeness"] == "partial" and sibling["completeness"] == "complete"



def package_role_styles(check):
    ink, fill = "#815529", "#bc88d1"
    for family, shape in ((family, shape) for family in ("component", "class")
                          for shape in ("folder", "frame", "rectangle", "card", "node", "cloud", "database")):
        body = f"skinparam packageStyle {shape}\npackage Frame {{\n  {family} Relay\n}}"
        roles = (("group", True), ("package", shape == "folder" or family == "class"))
        if shape != "folder":
            roles += ((shape, family == "component"),)
        for role, expected in roles:
            source = styled(role, body, f"BackGroundColor {fill}\nLineColor {ink}")
            for svg in check.svgs(source):
                assert bool(stroke_shapes(svg, ink)) == expected, (family, shape, role)
                assert any(e.get("fill", "").lower() == fill for e in svg.iter()) == expected

    cloud = "skinparam packageStyle cloud\npackage Outer {\ncomponent Relay\n}"
    legacy = f"skinparam PackageBorderColor {ink}\nskinparam PackageBackgroundColor {fill}\n"
    scoped = f"skinparam package {{\nBorderColor {ink}\nBackgroundColor {fill}\n}}\n"
    override = "skinparam CloudBorderColor #ce1284\n"
    for settings, expected in ((legacy, ink), (scoped, ink),
                               (legacy + override, "#ce1284"), (override + legacy, ink)):
        for svg in check.svgs(block(settings + cloud)):
            assert stroke_shapes(svg, expected)
            assert any(e.get("fill", "").lower() == fill for e in svg.iter())

    for shape, chamfer in (("rectangle", True), ("frame", False), ("card", False)):
        body = f"skinparam packageStyle {shape}\npackage Frame {{\ncomponent Relay\n}}"
        source = styled("group", body, f"BackGroundColor {fill}\nDiagonalCorner 8")
        oracle, native = check.svgs(source)
        item = next(e for e in oracle.iter() if e.get("fill", "").lower() == fill)
        assert (item.tag == SVG + "path") == chamfer
        item = next(e for e in native.iter() if e.get("fill", "").lower() == fill)
        assert (item.get("d").count(" L") >= 7) == chamfer


def sequence_fragment_geometry(check):
    tab, border = "#bc88d1", "#815529"
    body = "participant A\nparticipant B\nalt Ready\nA -> B\nelse Later\nB -> A\nend"

    def source(radius, header_radius):
        settings = f"""<style>
group {{
  RoundCorner {radius}
  LineColor {border}
  LineThickness 4
  LineStyle 6-2
}}
groupHeader {{
  BackGroundColor {tab}
  RoundCorner {header_radius}
}}
</style>
{body}"""
        return block(settings)

    for round_ in (False, True):
        for index, svg in enumerate(check.svgs(source(18 if round_ else 0, 0 if round_ else 18))):
            item, = (element for element in svg.iter(SVG + "path")
                     if element.get("fill", "").lower() == tab)
            curve = "A" if index == 0 else " Q"
            outline = item.get("d")
            assert (curve in outline) == round_
            if round_:
                if index == 0:
                    frame = next(e for e, _ in stroke_shapes(svg, border)
                                 if e.tag == SVG + "rect")
                    radius = float(re.search(r"A([\d.]+),", outline)[1])
                    assert radius == float(frame.get("rx")) == 9
                else:
                    left, _, start, _ = map(float, re.search(
                        r"Q\s*([\d.]+)[, ]+([\d.]+)[, ]+([\d.]+)[, ]+([\d.]+)", outline
                    ).groups())
                    assert start - left == 9
            patterns = [(float(css.get("stroke-width", 1)), re.split(r"[, ]+", css["stroke-dasharray"]))
                        for _, css in stroke_shapes(svg, border) if "stroke-dasharray" in css]
            assert (1.0, ["2", "2"]) in patterns and (4.0, ["6", "2"]) in patterns

    colored = source(18, 0).replace(b"alt Ready", b"alt #LightBlue Ready").replace(
        b"else Later", b"else #LightPink Later"
    )
    for index, svg in enumerate(check.svgs(colored)):
        shapes = list(svg.iter())
        first = next(e for e in shapes if e.get("fill", "").lower() == "#add8e6")
        last = next(e for e in shapes if e.get("fill", "").lower() == "#ffb6c1")
        assert shapes.index(first) < shapes.index(last)
        assert any(shapes.index(e) > shapes.index(last) and e.get("fill") == "none"
                   for e, _ in stroke_shapes(svg, border))
        if index == 0:
            assert first.get("rx") == "9"
            assert last.get("d").count("A9,9") == 2
        else:
            assert first.get("d").count(" Q") == 4
            assert last.get("d") == first.get("d")
            group = next(group for group in svg.iter(SVG + "g") if last in list(group))
            clip = next(group.iter(SVG + "clipPath"))
            assert group.get("clip-path") == f"url(#{clip.get('id')})"
            frame_top = float(re.search(r"M\s*[\d.]+[, ]+([\d.]+)", first.get("d"))[1])
            assert float(next(clip.iter(SVG + "rect")).get("y")) > frame_top
    assert_png(check.png(colored), ("#add8e6", "#ffb6c1"), ())

    radius_only = source(18, 0).replace(
        f"  LineColor {border}\n  LineThickness 4\n  LineStyle 6-2\n".encode(), b""
    )
    for svg in check.svgs(radius_only):
        fixed_dividers = [
            css for element in svg.iter()
            if re.split(r"[, ]+", (css := styles(element)).get("stroke-dasharray", "")) == ["2", "2"]
            and float(css.get("stroke-width", 1)) == 1
        ]
        assert len(fixed_dividers) == 1


def state_markers(check):
    start_fill, start_line = "#bc88d1", "#815529"
    end_fill, end_line, inline = "#177442", "#a86329", "#ffd700"
    body = "[*] --> Relay\nRelay --> [*]"

    def source(start_width=4, end_stroke=end_line, suffix=""):
        return block(f"""<style>
stateDiagram {{
  circle {{
    start {{
      BackGroundColor {start_fill}
      LineColor {start_line}
      LineThickness {start_width}
      LineStyle 6-2
      Shadowing 6
    }}
    end {{
      BackGroundColor {end_fill}
      LineColor {end_stroke}
      LineThickness 3
      LineStyle 4-2
      Shadowing 6
    }}
  }}
}}
</style>
{body}{suffix}""")

    for svg in check.svgs(source()):
        initial, = stroke_shapes(svg, start_line)
        assert initial[0].get("fill").lower() == start_fill
        assert float(initial[1]["stroke-width"]) == 4
        assert re.split(r"[, ]+", initial[1]["stroke-dasharray"]) == ["6", "2"]
        ring, dot = stroke_shapes(svg, end_line)
        assert ring[0].get("fill") in {"none", None}
        assert float(ring[1]["stroke-width"]) == 3
        assert re.split(r"[, ]+", ring[1]["stroke-dasharray"]) == ["4", "2"]
        assert dot[0].get("fill").lower() == end_fill
        assert float(dot[1].get("stroke-width", 1)) == 1
        assert "stroke-dasharray" not in dot[1]
        assert list(svg.iter(SVG + "filter"))
    assert_png(check.png(source()), (start_fill, start_line, end_fill, end_line), ())
    for svg in check.svgs(source(end_stroke="transparent")):
        assert not stroke_shapes(svg, end_line)
        assert any(e.get("fill", "").lower() == end_fill and styles(e).get("stroke") in {None, "none"}
                   for e in svg.iter())
    for svg in check.svgs(source(suffix=" #gold")):
        assert any(e.get("fill", "").lower() == inline for e, _ in stroke_shapes(svg, end_line))
    assert check.inspect(source(), "model") == check.inspect(source(start_width=6), "model")



def text_paint(svg, label):
    parents = {child: parent for parent in svg.iter() for child in parent}
    matches = []
    for element in svg.iter():
        if element.tag == SVG + "text" and (element.text or "").strip() == label:
            matches.append(element)
        if element.tag == SVG + "title" and (element.text or "").strip() == label:
            parent = parents[element]
            matches.extend(child for child in parent if child.tag == SVG + "path")
    values = []
    for element in matches:
        css = {}
        while element is not None:
            css = styles(element) | css
            element = parents.get(element)
        values.append((css.get("fill", "").lower(), float(css.get("fill-opacity", 1))))
    return values


def text_alpha_styles(check):
    ink, link = "#815529", "#a86329"

    high = 128 / 255
    for role, host, text in (
        ("component", "component Cedar", "Cedar"),
        ("class", "class Cedar", "Cedar"),
        ("object", "object Cedar", "Cedar"),
        ("participant", "participant Cedar", "Cedar"),
        ("state", "state Cedar", "Cedar"),
        ("activity", "start\n:Cedar;\nstop", "Cedar"),
        ("activity", "start\nif (Cedar) then (Yes)\n:Ship;\nendif\nstop", "Cedar"),
        ("title", "title Cedar\ncomponent Relay", "Cedar"),
        ("note", "component Relay\nnote right of Relay: Cedar", "Cedar"),
        ("robust", 'robust "Lane" as A\n@0\nA is Cedar\n@1\nA is Completion', "Cedar"),
    ):
        for svg in check.svgs(styled(role, host, f"FontColor {ink}80")):
            matches = text_paint(svg, text)
            assert matches and all(color == ink and abs(alpha - high) < 0.0001
                                   for color, alpha in matches), (role, matches)

    body = "participant A\nparticipant B\nA -> B : Cedar <color:red>Relay</color> Trail"
    source = styled("arrow", body, f"FontColor {ink}80")
    for svg in check.svgs(source):
        assert all(abs(text_paint(svg, label.strip())[0][1] - high) < 0.0001
                   for label in ("Cedar", "Trail"))
        assert text_paint(svg, "Relay") == [("#ff0000", 1.0)]
    for svg in check.svgs(source.replace(b"color:red", b"color:#17744240")):
        color, opacity = text_paint(svg, "Relay")[0]
        assert color == "#177442" and abs(opacity - 64 / 255) < 0.0001
    html = source.replace(b"<color:red>Relay</color>", b'<font color="#17744240">Relay</font>')
    for svg in check.svgs(html):
        color, opacity = text_paint(svg, "Relay")[0]
        assert color == ink and abs(opacity - high) < 0.0001
    oracle, native = check.svgs(html.replace(b"#17744240", b"transparent"))
    assert not text_paint(oracle, "Relay")
    assert text_paint(native, "Relay") == [("#000000", 0.0)]

    for alias, color, alpha in (("red", "#ff0000", 1.0), ("#17744240", "#177442", 64 / 255)):
        stereotype = styled(
            "component",
            f"skinparam ComponentStereotypeFontColor {alias}\ncomponent Cedar <<Tree>>",
            f"FontColor {ink}80",
        )
        for svg in check.svgs(stereotype):
            assert text_paint(svg, "«Tree»")[0][0] == color
            assert abs(text_paint(svg, "«Tree»")[0][1] - alpha) < 0.0001
            assert text_paint(svg, "Cedar")[0][0] == ink
            assert abs(text_paint(svg, "Cedar")[0][1] - high) < 0.0001

    bands = "rectangle Panel [\n== Heading\nSample row\n]"
    baseline = check.svgs(styled("rectangle", bands, f"FontColor {ink}"))
    translucent = check.svgs(styled("rectangle", bands, f"FontColor {ink}80"))
    for before, after in zip(baseline, translucent):
        assert before.get("width") == after.get("width")
        assert before.get("height") == after.get("height")
        for label in ("Heading", "Sample row"):
            assert abs(text_paint(after, label)[0][1] - high) < 0.0001

    body = "participant A\nparticipant B\nA -> B : [[https://example.test Cedar]]"
    def linked(color):
        return styled("arrow", body, f"HyperLinkColor {color}\nHyperlinkUnderlineThickness 3\nHyperlinkUnderlineStyle 4-2")
    for index, svg in enumerate(check.svgs(linked(link + "80"))):
        assert text_paint(svg, "Cedar")[0][0] == link
        assert abs(text_paint(svg, "Cedar")[0][1] - high) < 0.0001
        if index:
            (_, stroke), = stroke_shapes(svg, link)
            assert abs(float(stroke["stroke-opacity"]) - high) < 0.0001
            assert float(stroke["stroke-width"]) == 3
            assert re.split(r"[, ]+", stroke["stroke-dasharray"]) == ["4", "2"]
        assert any("https://example.test" in e.attrib.values() for e in svg.iter(SVG + "a"))
    clear = linked("transparent")
    oracle, native = check.svgs(clear)
    assert not text_paint(oracle, "Cedar")
    assert text_paint(native, "Cedar") == [("#000000", 0.0)]
    assert check.inspect(linked("#a8632900"), "model") == check.inspect(linked("#a8632980"), "model")

    source = block(f"""<style>
root {{
  BackGroundColor transparent
}}
arrow {{
  HyperLinkColor {link}80
  HyperlinkUnderlineThickness 5
}}
</style>
{body}""")
    java_png = run(check.java[:-1] + ["-tpng"], source)
    for png in (java_png, check.png(source)):
        image = Image.open(BytesIO(png)).convert("RGBA")
        expected = tuple(bytes.fromhex(link[1:]))
        assert any(120 <= alpha <= 132 and max(abs(a - b) for a, b in zip((r, g, b), expected)) < 10
                   for r, g, b, alpha in image.getdata())


def minimum_width_styles(check):
    legacy = "skinparam MinClassWidth 250\n"
    for host in ("class Cedar", "object Cedar", "component Cedar", "participant Cedar",
                 "collections Cedar", "start\n:Cedar;\nstop"):
        for initial, configured in zip(check.svgs(block(host)), check.svgs(block(legacy + host))):
            assert float(initial.get("width").removesuffix("px")) < 250
            assert float(configured.get("width").removesuffix("px")) >= 250
    for host in ("actor Cedar", "state Cedar"):
        for initial, configured in zip(check.svgs(block(host)), check.svgs(block(legacy + host))):
            assert initial.get("width") == configured.get("width")
    for width in ("0", "-1"):
        source = styled("class", "class Cedar", f"MinimumWidth {width}").replace(
            b"@startuml\n", b"@startuml\n" + legacy.encode(), 1
        )
        for before, after in zip(check.svgs(block("class Cedar")), check.svgs(source)):
            assert before.get("width") == after.get("width")
    for svg in check.svgs(styled("class", "class Cedar", "MinimumWidth 250.5")):
        assert float(svg.get("width").removesuffix("px")) >= 250.5
    classifier = "class Relay\ninterface Cedar <<checked>>"
    selected = styled(".checked", classifier, "MinimumWidth 250")
    for before, after in zip(check.svgs(block(classifier)), check.svgs(selected)):
        assert float(after.get("width").removesuffix("px")) > float(before.get("width").removesuffix("px"))
    activity = "start\n:X;\nstop"
    original = check.svgs(block(activity))
    for width in ("0", "-1"):
        source = styled("activity", activity, f"MinimumWidth {width}").replace(
            b"@startuml\n", b"@startuml\n" + legacy.encode(), 1
        )
        for before, after in zip(original, check.svgs(source)):
            assert before.get("width") == after.get("width")


def transparent_outline_only(check):
    for role, oracle_fill in (("rectangle", "#f1f1f1"), ("participant", "#e2e2f0")):
        body = f"{role} Cedar"
        for source in (
            styled(role, body, "LineColor transparent"),
            block(f"skinparam {role}BorderColor transparent\n{body}"),
        ):
            for svg, fill in zip(check.svgs(source), (oracle_fill, "#f7fafc")):
                contours = [styles(e) for e in svg.iter() if e.get("fill", "").lower() == fill]
                assert contours and all(css.get("stroke") in {None, "none"} for css in contours)



def symbol_title_styles(check):
    ink, border, surface = "#815529", "#a86329", "#bc88d1"

    def rule(roles, properties):
        return "\n".join(f"{role} {{" for role in roles.split()) + "\n" + properties + "\n" + "}\n" * len(roles.split())

    def decorate(roles, source):
        properties = f"FontColor {ink}\nFontSize 22\nFontStyle bold\nLineColor {border}\nLineThickness 4\nBackGroundColor {surface}"
        return block(f"<style>\n{rule(roles, properties)}</style>\n{source}")

    for role, line in (("component", "component"), ("rectangle", "rectangle"),
                       ("node", "node"), ("usecase", "usecase")):
        for declaration, has_title_font in ((f"{line} Cedar", True), (f'{line} "Cedar" as C', False)):
            for svg in check.svgs(decorate(f"{role} title", declaration)):
                assert stroke_shapes(svg, border)
                assert any(e.get("fill", "").lower() == surface for e in svg.iter())
                glyphs = text_paint(svg, "Cedar")
                assert glyphs and (glyphs[0][0] == ink) == has_title_font, (role, declaration, glyphs)

    for scope, body, title in (
        ("package title", "package Cedar {\nclass Relay\n}", "Cedar"),
        ("component composite title", "component Cedar {\ncomponent Relay\n}", "Cedar"),
    ):
        for svg in check.svgs(decorate(scope, body)):
            assert text_paint(svg, title)[0][0] == ink
            assert text_paint(svg, "Relay")[0][0] != ink
            assert not stroke_shapes(svg, border)
            assert all(e.get("fill", "").lower() != surface for e in svg.iter())

    states = "state Cedar {\nstate Relay\n}"
    for scope, expected in (("state title", True), ("state composite title", False)):
        for svg in check.svgs(decorate(scope, states)):
            for label in ("Cedar", "Relay"):
                assert (text_paint(svg, label)[0][0] == ink) == expected
            assert not stroke_shapes(svg, border)

    implicit = "[*] --> Cedar\nCedar --> Pine : Open"
    source = decorate("state title", implicit)
    for svg in check.svgs(source):
        assert all(text_paint(svg, label)[0][0] == ink for label in ("Cedar", "Pine"))
        assert text_paint(svg, "Open")[0][0] != ink
    assert check.inspect(source, "model") == check.inspect(source.replace(ink.encode(), b"#915021"), "model")

    legacy = block(f"skinparam TitleFontColor {ink}\ncomponent Cedar")
    for svg in check.svgs(legacy):
        assert text_paint(svg, "Cedar")[0][0] != ink


def header_width_styles(check):
    name = "Cedar grove staging relay"
    body = f'class "{name}" as C {{\n  attribute\n}}'
    def width(value):
        return block(f"<style>\nclass {{\n  header {{\n    MaximumWidth {value}\n  }}\n}}\n</style>\n{body}")
    def stays_on_one_line(svg):
        rows = {}
        for glyph in svg.iter(SVG + "text"):
            rows.setdefault(glyph.get("y"), []).append(
                (float(glyph.get("x")), glyph.text or "")
            )
        return bool(text_paint(svg, name)) or any(
            " ".join(" ".join(part for _, part in sorted(row)).split()) == name
            for row in rows.values()
        )
    for wide, narrow in zip(check.svgs(width(500)), check.svgs(width(46))):
        assert stays_on_one_line(wide) and not stays_on_one_line(narrow)
        assert text_paint(wide, "attribute") and text_paint(narrow, "attribute")
        assert float(wide.get("width").removesuffix("px")) > float(narrow.get("width").removesuffix("px"))
        assert float(wide.get("height").removesuffix("px")) < float(narrow.get("height").removesuffix("px"))


def component_interface_minimum(check):
    diagram = "component Relay\ninterface Cedar\nRelay -- Cedar"
    def source(width):
        return styled("interface", diagram, f"MinimumWidth {width}")
    biggest = check.svgs(source(250))
    baseline = check.svgs(source(0))
    for before, after in zip(baseline, biggest):
        assert float(after.get("width").removesuffix("px")) > float(before.get("width").removesuffix("px"))
    def circle_width(svg):
        ellipse = next(svg.iter(SVG + "ellipse"), None)
        if ellipse is not None:
            return 2 * float(ellipse.get("rx"))
        curve = next(e.get("d") for e in svg.iter(SVG + "path")
                     if e.get("stroke") == "#465b73" and e.get("d", "").count(" C") == 4)
        x = tuple(map(float, re.findall(r"-?[\d.]+", curve)[::2]))
        return max(x) - min(x)
    for before, after in zip(baseline, biggest):
        assert abs(circle_width(before) - circle_width(after)) < 0.0001
    assert check.inspect(source(100), "model") == check.inspect(source(250), "model")


def wide_compound_headings(check):
    for role, parent, child in (
        ("component composite title", "component", "component"),
        ("package title", "package", "component"),
        ("state title", "state", "state"),
    ):
        names = role.split()
        rules = "\n".join(f"{name} {{" for name in names)
        settings = f"<style>\n{rules}\nFontSize 38\n" + "}\n" * len(names) + "</style>"
        source = block(f"{settings}\n{parent} Cedarwood {{\n{child} X\n}}\n{child} Harbor")
        for svg in check.svgs(source):
            assert text_paint(svg, "Cedarwood") and text_paint(svg, "X")
            assert text_paint(svg, "Harbor")
            assert float(svg.get("width").removesuffix("px")) > 200
        native = check.svgs(source)[1]
        parents = {child: parent for parent in native.iter() for child in parent}
        label = next(e for e in native.iter(SVG + "title") if e.text == "Cedarwood")
        glyph = next(parents[label].iter(SVG + "path"))
        coords = tuple(map(float, re.findall(r"-?[\d.]+", glyph.get("d"))[::2]))
        group = parents[parents[label]]
        while not group.get("transform"):
            group = parents[group]
        x = float(re.search(r"translate\((-?[\d.]+)", group.get("transform"))[1])
        assert 0 <= x + min(coords) < x + max(coords) < float(native.get("width"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--diagrs", required=True, type=Path)
    parser.add_argument("--java", default="java")
    parser.add_argument("--jar", required=True, type=Path)
    args = parser.parse_args()
    assert hashlib.sha256(args.jar.read_bytes()).hexdigest() == JAR_SHA256
    check = Check(args.diagrs.resolve(), args.java, args.jar.resolve())
    shapes = (
        "folder", "frame", "rectangle", "rect", "node", "cloud", "database", "card",
        "agent", "storage", "component1", "component2", "artifact", "invalid",
    )
    cases = [(family, shape) for family in ("component", "class") for shape in shapes]
    with ThreadPoolExecutor(max_workers=5) as pool:
        list(pool.map(lambda case: package(check, *case), cases))
    heads(check)
    decoration(check)
    measurements(check)
    backgrounds(check)
    for role, content in [
        ("arrow", "participant A\nparticipant B\nA -> B : [[https://example.test linked text]]"),
        ("arrow", "state A\nstate B\nA --> B : [[https://example.test linked text]]"),
        ("activity", "start\n:[[https://example.test linked text]];\nstop"),
        ("note", "component A\nnote right of A: [[https://example.test linked text]]"),
        ("arrow", 'robust "Lane One" as A\nrobust "Lane Two" as B\n@0\nA is low\nB is high\n'
                  'A -> B : [[https://example.test linked text]]'),
    ]:
        hyperlink(check, role, content)
    legacy_hyperlink_controls(check)
    typed_bands(check)
    aligned_labels(check)
    translucent_canvas(check)
    extra_connectors(check)
    unranked_detour(check)
    activity_parallel(check)
    compound_activity_tracks(check)
    transparent_heads(check)
    port_decoration(check)
    host_geometry(check)
    surface_opacity(check)
    terminal_and_corner_styles(check)
    spaced_activity_tracks(check)
    sequence_decoration(check)
    sequence_message_alignment(check)
    timing_host_styles(check)
    transparent_outlines(check)
    transparent_connectors(check)
    stroke_opacity(check)
    standalone_data_styles(check)
    package_role_styles(check)
    sequence_fragment_geometry(check)
    state_markers(check)
    text_alpha_styles(check)
    minimum_width_styles(check)
    transparent_outline_only(check)
    symbol_title_styles(check)
    header_width_styles(check)
    component_interface_minimum(check)
    wide_compound_headings(check)
    wrap_strategies(check)
    print("Pinned package and decoration observations passed")


if __name__ == "__main__":
    main()
