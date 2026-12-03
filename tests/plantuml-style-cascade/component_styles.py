"""Check the shape and color observations shared with pinned Java PlantUML."""

import argparse
import hashlib
import io
from pathlib import Path
from xml.etree import ElementTree as ET

from PIL import Image

from check import JAR_SHA256, run, styles

FIXTURES = Path(__file__).resolve().parents[1] / "pipeline-consumer/fixtures/compatibility/component-style-gaps"


def shapes(svg, fill):
    return [shape for shape in svg.iter() if shape.get("fill", "").lower() == fill]


def box_mode(svg, fill, mode):
    boxes = shapes(svg, fill)
    assert all(box.tag.endswith("}rect") for box in boxes)
    assert len(boxes) == {"uml1": 3, "uml2": 4, "rectangle": 1}[mode], (fill, mode, len(boxes))
    body, *decorations = sorted(boxes, key=lambda box: -float(box.get("width")))
    if mode == "uml1":
        assert all(float(tab.get("x")) < float(body.get("x")) for tab in decorations)
    elif mode == "uml2":
        assert all(float(badge.get("x")) > float(body.get("x")) for badge in decorations)


def render(command, source, colors, labels):
    svg = ET.fromstring(run(command + ["-tsvg"], source))
    visible = [
        element.text for element in svg.iter()
        if element.tag.endswith(("}text", "}title")) and element.text
    ]
    assert all(any(label in text for text in visible) for label in labels), (labels, visible)
    with Image.open(io.BytesIO(run(command + ["-tpng"], source))) as raster:
        rgb = raster.convert("RGB")
        palette = rgb.getcolors(rgb.width * rgb.height)
        for color in colors:
            expected = bytes.fromhex(color[1:])
            # Java raster color conversion can shift a channel by one level.
            count = sum(
                count for count, sample in palette
                if all(abs(a - b) <= 2 for a, b in zip(sample, expected))
            )
            assert count > 5, color
    return svg


def component_modes(command, source, folder):
    pink, sky, gold, khaki = "#ffc0cb", "#87ceeb", "#ffd700", "#f0e68c"
    for requested in ("uml2", "UmL1", "rectangle", "unlisted", ""):
        directive = f"skinparam componentStyle {requested}\n".encode() if requested else b""
        case = source.replace(b"skinparam componentStyle uml2\n", directive)
        mode = {"UmL1": "uml1", "rectangle": "rectangle"}.get(requested, "uml2")
        svg = render(command, case, [pink, sky, gold, khaki], ["Route planner", "Forecast", "Clock"])
        for fill in (pink, sky, gold):
            box_mode(svg, fill, mode)
        box_mode(svg, khaki, "rectangle")

    for mode in ("uml2", "uml1", "rectangle"):
        case = folder.replace(b"componentStyle uml2", f"componentStyle {mode}".encode())
        svg = render(command, case, [pink, sky], ["Plan store", "Index reader", "Depot list"])
        box_mode(svg, sky, "uml2" if mode == "uml1" else mode)
        box_mode(svg, pink, mode)

    ordered = source.replace(b"componentStyle uml2", b"componentStyle uml1").replace(
        b"[Schedule]", b"skinparam componentStyle rectangle\n[Schedule]", 1
    )
    svg = render(command, ordered, [pink, sky, gold], ["Route planner", "Schedule", "Forecast"])
    box_mode(svg, pink, "uml1")
    box_mode(svg, sky, "rectangle")
    box_mode(svg, gold, "rectangle")


def other_symbols(command, node, use_case):
    for source in (node, node.replace(b"#Application{", b"#Application {")):
        colors = {"#c2f0ff": "#0000ff", "#ffd700": "#0000ff", "#ffc0cb": "#008000"}
        svg = render(command, source, colors, ["Crane cabinet", "Spare cabinet", "Panel rack"])
        for fill, stroke in colors.items():
            outline, = shapes(svg, fill)
            assert outline.tag.endswith(("}path", "}polygon"))
            assert styles(outline)["stroke"].lower() == stroke
    control = node.replace(b" #Application{", b" {")
    svg = render(command, control, ["#ffd700", "#ffc0cb"], ["Crane cabinet"])
    assert not shapes(svg, "#c2f0ff")
    assert len(shapes(svg, "#ffd700")) == 2

    for source in (use_case, use_case.replace(b'"Reserve bay" as (Reserve)', b"(Reserve bay) as Reserve")):
        svg = render(command, source, ["#ffc0cb"], ["Reserve bay", "Open gate", "after approval"])
        outline, = shapes(svg, "#ffc0cb")
        assert outline.tag.endswith("}ellipse") or outline.get("d", "").count("C") == 4


def tab_attachments(command):
    svg = render(command, (FIXTURES / "tab-routes.puml").read_bytes(), ["#ffc0cb"], ["Sink"])
    faces = [
        tuple(float(box.get(key)) for key in ("x", "y", "width", "height"))
        for box in shapes(svg, "#ffc0cb")
    ]
    assert len(faces) == 3
    body_x, *_ = max(faces, key=lambda face: face[2])
    tips = []
    for edge in svg.iter():
        if edge.get("stroke") != "#008000":
            continue
        head = edge.attrib["d"].rsplit("M", 1)[1]
        x, y = map(float, head.split("L")[1].split())
        visible_x = min(left for left, top, _, height in faces if top - 1e-8 <= y <= top + height + 1e-8)
        assert abs(x - visible_x) < 1e-8, (x, y, visible_x)
        tips.append(x)
    assert len(tips) == 4 and sum(x < body_x for x in tips) == 2


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jar", required=True, type=Path)
    parser.add_argument("--diagrs", required=True, type=Path)
    args = parser.parse_args()
    assert hashlib.sha256(args.jar.read_bytes()).hexdigest() == JAR_SHA256
    java = [
        "java", "-Djava.awt.headless=true", "-DPLANTUML_SECURITY_PROFILE=SANDBOX",
        "-jar", str(args.jar.resolve()),
    ]
    component, folder, node, use_case = [
        (FIXTURES / f"{name}.puml").read_bytes()
        for name in ("component", "folder", "node", "use-case")
    ]
    for source in (component, folder, node, use_case):
        assert run(java + ["-syntax", "-charset", "UTF-8"], source).splitlines()[0] == b"DESCRIPTION"
    for source in (
        node.replace(b"#Application{", b"#NoSuchColor{"),
        use_case.replace(b"as (Reserve)", b"as (Reserve"),
    ):
        assert run(java + ["-syntax", "-charset", "UTF-8"], source, 200).splitlines()[0] == b"ERROR"
    spaced_alias = use_case.replace(b"as (Reserve)", b"as (Reserve )")
    svg = ET.fromstring(run(java + ["-pipe", "-nometadata", "-tsvg"], spaced_alias))
    assert any(element.tag.endswith("}text") and element.text == "Reserve" for element in svg.iter())

    for engine in (java, [str(args.diagrs.resolve()), "plantuml"]):
        command = engine + ["-pipe", "-nometadata", "-charset", "UTF-8"]
        component_modes(command, component, folder)
        other_symbols(command, node, use_case)
    tab_attachments([str(args.diagrs.resolve()), "plantuml", "-pipe", "-nometadata"])
    print("Pinned Java and diagrs component-style SVG and PNG probes passed")


if __name__ == "__main__":
    main()
