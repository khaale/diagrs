"""Probe package enclosures and remaining host styles through the pinned oracle."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import re
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageChops

from check import Check, JAR_SHA256, SVG, assert_png, block, run, stroke_shapes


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
        assert any(max(rgb) < 225 for rgb in shadow_region.getdata())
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
    print("Pinned package and decoration observations passed")


if __name__ == "__main__":
    main()
