# /// script
# requires-python = ">=3.10"
# dependencies = ["jsonschema==4.25.1"]
# ///

"""Replay external PlantUML fixtures and the shape inventory into a local gallery."""

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from html import escape
from html.parser import HTMLParser
import json
import math
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
from urllib.parse import quote, unquote, urlsplit
from urllib.request import HTTPRedirectHandler, build_opener
from xml.etree import ElementTree

sys.dont_write_bytecode = True
import bpmn_oracle
import publish
import upstream

CATALOG = publish.HERE / "acceptance-cases.json"
BASELINE = publish.HERE / "acceptance-baseline.json"
SOURCE_LIMIT = 1024 * 1024


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


def verify_digest(data, expected, identity):
    actual = upstream.digest(data)
    if actual != expected:
        raise ValueError(f"{identity}: expected SHA-256 {expected}, got {actual}")


def external_url(origin, source, raw=False):
    repo, revision = origin["repository"], origin["revision"]
    path = quote(source["path"], safe="/")
    if raw:
        return f"https://raw.githubusercontent.com/{repo}/{revision}/{path}"
    return f"https://github.com/{repo}/blob/{revision}/{path}"


def external_source(case, catalog, cache, fetch):
    pin = case["source"]
    origin = catalog["sources"][pin["origin"]]
    cached = cache / f"{pin['sha256']}.puml"
    if cached.is_file():
        data = cached.read_bytes()
    elif fetch:
        url = external_url(origin, pin, raw=True)
        with build_opener(NoRedirect()).open(url, timeout=30) as response:
            data = response.read(SOURCE_LIMIT + 1)
        if len(data) > SOURCE_LIMIT:
            raise ValueError(f"{case['id']}: source exceeded the download limit")
        verify_digest(data, pin["sha256"], url)
        cached.write_bytes(data)
    else:
        raise ValueError(f"{case['id']}: cache miss for {cached.name}. Use --fetch to obtain the pinned file.")
    verify_digest(data, pin["sha256"], case["id"])
    if block := pin.get("block"):
        opening = re.escape(b"@startuml " + block["name"].encode())
        matches = re.findall(rb"^" + opening + rb"\r?\n.*?^@enduml(?:\r?\n|$)", data, re.MULTILINE | re.DOTALL)
        if len(matches) != 1:
            raise ValueError(f"{case['id']}: expected one block named {block['name']!r}")
        data = matches[0]
        verify_digest(data, block["sha256"], block["name"])
    return data, external_url(origin, pin)


def shape_inputs(shapes):
    component = 'component "Anchor" as A'
    for keyword in shapes["structural"]:
        case_id = "shape-" + keyword.replace("/", "-business")
        declaration = f'{keyword} "Inventory item" as X'
        if keyword in {"port", "portin", "portout"}:
            body = f'component "Host" as H {{\n{keyword} X\n}}\n{component}'
        else:
            body = f"{component}\n{declaration}"
        yield case_id, keyword, f"{body}\nA --> X"
    for keyword, declaration in shapes["shorthand"].items():
        yield f"shape-short-{keyword}", f"{keyword} shorthand", f"{component}\n{declaration} as X\nA --> X"
    for keyword in shapes["sequence"]:
        yield f"shape-seq-{keyword}", f"sequence {keyword}", (
            f'participant Anchor as A\n{keyword} "Inventory item" as X\nA -> X : request'
        )


def observe(executable, data, grants):
    request = {
        "source": {"name": "input.puml", "text": data.decode("utf-8")},
        "resources": [],
        "permissions": grants,
        "with_svg": True,
        "capture_render_errors": True,
    }
    process = subprocess.run([executable], input=json.dumps(request).encode(), capture_output=True,
                             check=True, timeout=120)
    observed = json.loads(process.stdout)
    if observed["block_count"] != 1 or len(observed["previews"]) != 1:
        raise ValueError("expected exactly one observed block")
    return observed


def tag(element):
    return element.tag.rsplit("}", 1)[-1]


def colors(svg):
    colors = set()
    for element in svg.iter():
        colors.update(color.lower() for color in re.findall(
            r"#[0-9a-fA-F]{6}\b", " ".join(element.get(name, "") for name in
                                          ("fill", "stroke", "style", "stop-color"))
        ))
    return sorted(colors)


def java_glyphs(svg):
    result = {}
    geometry = {"ellipse", "line", "path", "polygon", "rect"}
    for group in svg.iter():
        kind = group.get("class", "")
        if kind in {"entity", "cluster", "participant participant-head", "participant participant-tail"}:
            name = group.attrib["data-qualified-name"]
            result.setdefault(name, {})[kind] = [tag(e) for e in group if tag(e) in geometry]
    return result


def java_structure(svg):
    classes = Counter(node.get("class") for node in ElementTree.fromstring(svg).iter())
    return {kind: classes[kind] for kind in ("entity", "cluster", "link")}


def focused_glyphs(java, directory, aliases):
    sources = [(java.get("layout"), java.get("glyphs", {}))]
    if conventional := java.get("conventional_image"):
        root = ElementTree.parse(directory / conventional).getroot()
        sources.append(("source-default", java_glyphs(root)))
    found = {}
    for alias in aliases:
        for layout, glyphs in sources:
            names = [alias] if alias in glyphs else sorted(
                name for name in glyphs if name.endswith("." + alias)
            )
            if len(names) == 1:
                found[alias] = {"qualified_name": names[0], "layout": layout, "primitives": glyphs[names[0]]}
                break
            if names:
                found[alias] = {"ambiguous_qualified_names": names, "layout": layout}
                break
    return found


def routing_counts(svg, engine):
    """Count shafts only in the default-stroke orthogonal routing fixtures."""
    chains = []
    if engine == "java":
        segments = []
        # ELK emits its arrows as top-level lines followed by an arrowhead polygon.
        for child in svg.find("{http://www.w3.org/2000/svg}g"):
            if "stroke:#181818;" not in child.get("style", ""):
                continue
            if tag(child) == "line":
                endpoints = [tuple(float(child.get(k + i)) for k in "xy") for i in "12"]
                segments.append(endpoints)
            elif tag(child) == "polygon" and segments:
                chain = [segments.pop()]
                while segments and segments[-1][1] == chain[0][0]:
                    chain.insert(0, segments.pop())
                chains.append(chain)
                segments.clear()
    else:
        for path in svg.iter("{http://www.w3.org/2000/svg}path"):
            data = path.get("d", "")
            if path.get("stroke") != "#465b73" or " M" not in data:
                continue
            shaft = data.split(" M", 1)[0]
            points = [tuple(map(float, point)) for point in re.findall(r"[ML]([-\d.]+) ([-\d.]+)", shaft)]
            if points:
                chains.append(list(zip(points, points[1:])))
    horizontal, vertical = [], []
    bends = 0
    epsilon = 1e-5
    for index, chain in enumerate(chains):
        axes = []
        for (x1, y1), (x2, y2) in chain:
            if abs(x1 - x2) < epsilon and abs(y1 - y2) < epsilon:
                continue
            if abs(x1 - x2) < epsilon:
                vertical.append((index, x1, min(y1, y2), max(y1, y2)))
                axes.append("v")
            elif abs(y1 - y2) < epsilon:
                horizontal.append((index, y1, min(x1, x2), max(x1, x2)))
                axes.append("h")
            else:
                return {"unavailable": "a candidate shaft is non-orthogonal"}
        bends += sum(a != b for a, b in zip(axes, axes[1:]))
    if not chains:
        return {"unavailable": "no default-stroke orthogonal shafts found"}
    crossings = sum(i != j and x1 + epsilon < x < x2 - epsilon and y1 + epsilon < y < y2 - epsilon
                    for i, y, x1, x2 in horizontal for j, x, y1, y2 in vertical)
    shared = near_parallel = 0.0
    for direction in (horizontal, vertical):
        tracks = sorted(direction, key=lambda section: section[1])
        for index, (edge, lane, start, end) in enumerate(tracks):
            for other, next_lane, next_start, next_end in tracks[index + 1:]:
                gap = next_lane - lane
                if gap >= 6.0 - epsilon:
                    break
                if edge == other:
                    continue
                overlap = min(end, next_end) - max(start, next_start)
                if overlap > epsilon:
                    near_parallel += overlap
                    if gap < epsilon:
                        shared += overlap
    return {"shafts": len(chains), "proper_crossings": crossings, "bends": bends,
            "shared_shaft_length_px": round(shared, 1),
            "near_parallel_length_px": round(near_parallel, 1)}


def rendered(svg, file, engine, routing):
    root = ElementTree.fromstring(svg)
    if tag(root) != "svg" or not len(root):
        raise ValueError(f"{file}: expected a populated SVG")
    result = {
        "image": file,
        "view_box_size": list(bpmn_oracle.svg_dimensions(svg)),
        "native_size": [float(root.attrib[axis].removesuffix("px")) for axis in ("width", "height")],
        "palette": colors(root),
    }
    if engine == "java":
        result["glyphs"] = java_glyphs(root)
    if routing:
        result["routing"] = routing_counts(root, engine)
    return result


def probe_outline(path):
    svg = ElementTree.parse(path).getroot()
    geometry = Counter()
    labels = []
    for element in svg.iter():
        kind = tag(element)
        if kind == "title" and element.text:
            labels.append(element.text)
        if kind in {"ellipse", "line", "path", "polygon", "rect"} and element.get("stroke"):
            geometry[kind] += 1
    return {"stroked_primitives": dict(geometry), "labels": labels}


def endpoint_coverage(source, model):
    authored = Counter((a.strip("[]"), b.strip("[]")) for a, b in re.findall(
        r"(?m)^\s*(\[[^\]\n]+\]|\w+)\s+(?:-->|\.\.>)\s+(\[[^\]\n]+\]|\w+)", source
    ))
    recovered = Counter((edge["source"], edge["target"]) for edge in (model or {}).get("edges", {}).values())
    return {"authored_subset": sum(authored.values()), "matched": sum((authored & recovered).values())}


def run_case(java, executable, output, entry):
    case_id, title, source, origin, runs, routing, stress = entry
    root = output / case_id
    root.mkdir()
    input_file = root / "input.puml"
    input_file.write_bytes(source)
    case = {"id": case_id, "input": {"name": "input.puml", "file": "input.puml"}, "previews": [{}]}
    facts, blocks = upstream.prepare_case(case, publish.BASELINE, root.joinpath)
    refs, assets = upstream.render_case(java, case, facts, blocks, root.joinpath)
    ref = refs[0]
    java_result = {k: v for k, v in ref.items() if k not in {"svg_sha256", "elk"}}
    reference_file = upstream.asset_name(case, 1)
    if ref["status"] == "accepted":
        if origin and ref["type"] == "DESCRIPTION":
            java_result["source_settings_structure"] = java_structure(assets[reference_file])
        if elk := ref.get("elk"):
            if elk["status"] == "accepted":
                if elk["svg_sha256"] != ref["svg_sha256"]:
                    java_result["conventional_image"] = reference_file
                reference_file = upstream.elk_asset_name(case, 1)
                java_result["layout"] = "ELK"
            else:
                java_result["elk"] = elk
                java_result["layout"] = "source-default"
        else:
            java_result["layout"] = "source-default"
        java_result.update(rendered(assets[reference_file], reference_file, "java",
                                    routing and java_result["layout"] == "ELK"))
    for name, svg in assets.items():
        (root / name).write_bytes(svg)
    result = {
        "id": case_id, "title": title, "origin": origin, "stress": stress,
        "input_sha256": facts["source"]["sha256"], "java": java_result, "diagrs": [],
    }
    for run in runs:
        observed = observe(executable, source, run["grants"])
        preview = observed.pop("previews")[0]
        (root / f"{run['id']}-observation.json").write_text(json.dumps(observed, ensure_ascii=False, indent=2) + "\n")
        block = observed["blocks"]["1"]
        summary = {
            "id": run["id"], "grants": run["grants"], "family": block["family"],
            "completeness": block["completeness"],
            "diagnostics": block["diagnostics"], "resource_requests": observed["resource_requests"],
            "resolved_bundled": [{"name": source["name"], "sha256": upstream.digest(source["text"].encode())}
                                 for source in observed["bundled_sources"]],
            "model": block["model"], "presentation": block.get("presentation"),
        }
        if routing:
            summary["endpoint_coverage"] = endpoint_coverage(source.decode(), block["model"])
        if "svg" in preview:
            file = f"{run['id']}-diagrs.svg"
            svg = preview["svg"].encode()
            (root / file).write_bytes(svg)
            summary["preview"] = {"engine": preview["engine"], **rendered(
                svg, file, "diagrs", routing and preview["engine"] == "elk"
            )}
        else:
            summary["preview"] = preview
        result["diagrs"].append(summary)
    return result


def model_summary(model, focus):
    model = model or {}
    elements = model.get("elements", {})
    nodes = {
        label: {k: elements[label].get(k) for k in ("kind", "implicit", "parent")}
        for label in focus if label in elements
    }
    return {
        "node_kinds": dict(sorted(Counter(node["kind"] for node in elements.values()).items())),
        "nested_nodes": sum(node["parent"] is not None for node in elements.values()),
        "relations": model.get("relation_count", len(model.get("messages", []))),
        "focus": nodes,
        "participant_count": model.get("participant_count"),
    }


def is_explicit_kind(node, kind):
    observed = node.get("kind")
    return not node.get("implicit") and observed in (kind, f"Symbol({kind})")


def observation_digest(fact):
    return upstream.digest(json.dumps(fact, ensure_ascii=False, sort_keys=True).encode("utf-8"))


def snapshot(results, catalog, output):
    focus = {case["id"]: case.get("focus", {}) for case in catalog["external"]}
    generic = output / "shape-seq-participant/default-diagrs.svg"
    expected_sequence_svg = generic.read_bytes() if generic.exists() else None
    evidence = {}
    for case in results:
        case_id = case["id"]
        target = focus.get(case_id, {})
        if case_id.startswith("shape-") and not case_id.startswith("shape-seq-"):
            target = {"X": None}
        java = case["java"]
        record = {"java": {k: v for k, v in java.items() if k != "glyphs"}, "stress": case["stress"],
                  "input_sha256": case["input_sha256"], "diagrs": []}
        if case_id.startswith("shape-"):
            record["java"]["target_glyph_primitives"] = focused_glyphs(java, output / case_id, ["X"]).get("X")
        elif target:
            record["java"]["focused_glyph_primitives"] = focused_glyphs(java, output / case_id, target)
        for run in case["diagrs"]:
            details = {k: run[k] for k in ("id", "grants", "family", "completeness",
                                            "resource_requests", "resolved_bundled", "preview")}
            details["diagnostics"] = dict(sorted(Counter(d["kind"] for d in run["diagnostics"]).items()))
            details["model"] = model_summary(run["model"], target)
            details["model_sha256"] = observation_digest(run["model"])
            if "endpoint_coverage" in run:
                details["endpoint_coverage"] = run["endpoint_coverage"]
            if targets := run.get("presentation"):
                details["annotation_count"] = len(targets["document"]["annotations"])
                details["styled_elements"] = len(targets.get("styles", {}))
                details["presentation_sha256"] = observation_digest(targets)
            if case_id.startswith("shape-") and "image" in run["preview"]:
                details["rendered_probe"] = probe_outline(output / case_id / run["preview"]["image"])
            if case_id.startswith("shape-seq-") and "image" in run["preview"] and expected_sequence_svg is not None:
                visual = output / case_id / run["preview"]["image"]
                details["matches_plain_participant_svg"] = visual.read_bytes() == expected_sequence_svg
            record["diagrs"].append(details)
        evidence[case_id] = record
    return evidence


def gallery(results, evidence, catalog, revision, renderer, include_audit=False):
    panels = [
        '<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">',
        '<title>PlantUML acceptance evidence</title><style>body{font:16px system-ui;margin:2rem;color:#253346;overflow-wrap:anywhere}',
        'section{padding:1rem 0;border-top:1px solid #ccd5dc}',
        '.pair{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:1rem}',
        '@media(max-width:50rem){body{margin:1rem}.pair{grid-template-columns:minmax(0,1fr)}}',
        'figure{box-sizing:border-box;margin:0;padding:1rem;border:1px solid #ccd5dc;min-width:0;',
        'display:grid;grid-template-rows:subgrid;grid-row:span 2}',
        '.viewport{overflow:auto;max-height:70vh;background:#f6f8fa}',
        '.viewport img{display:block;width:min(var(--native-width),var(--fit-width),var(--fit-height));height:auto}',
        '#native-size:checked ~ main img{width:var(--native-width)}',
        'pre{overflow:auto}figcaption{line-height:1.55;margin-bottom:1rem}details{margin:.5rem 0}</style>',
        '<h1>PlantUML acceptance evidence</h1>',
        '<p><a href="report.json">Full observations</a> · <a href="snapshot.json">Compact evidence</a>'
        + (' · <a href="visual-audit/index.html">Native-scale visual audit</a>' if include_audit else '') + '</p>',
        f'<p>Recorded diagrs checkout revision <code>{escape(revision)}</code></p>',
        '<p>Both previews in a pair share the same scale. Open an image to view its original SVG. '
        'Analysis completeness describes parser and model coverage. Inspect the SVGs for visual fidelity.</p>',
        '<input type="checkbox" id="native-size"> <label for="native-size">Native size (1 SVG px per CSS px)</label>',
        '<main>',
    ]

    def panel(case_id, label, rendered_preview, bounds, analysis=None):
        result = [f'<figure><figcaption><strong>{escape(label)}</strong>']
        if analysis is not None:
            family = analysis["family"] or "no family model"
            result.append(f'<br>Analysis: {escape(analysis["completeness"].lower())} · {escape(family)}')
        if image := rendered_preview.get("image"):
            width, height = rendered_preview["native_size"]
            max_width, max_height = bounds
            style = (f"--native-width:{width}px;--fit-width:{100 * width / max_width:.8f}%;"
                     f"--fit-height:{70 * width / max_height:.8f}vh;aspect-ratio:{width}/{height}")
            href = quote(f"{case_id}/{image}")
            result.append(f'<br>Preview: rendered · {width:g} × {height:g} px</figcaption>'
                          f'<div class="viewport"><a href="{href}"><img src="{href}" loading="lazy" '
                          f'style="{style}" alt="{escape(label)}"></a></div>')
        else:
            message = rendered_preview.get("message", rendered_preview.get("unavailable", "No image"))
            result.append(f'<br>Preview: unavailable</figcaption><p>{escape(message)}</p>')
        result.append('</figure>')
        return result

    external = {case["id"]: case for case in catalog["external"]}
    for case in results:
        case_id = case["id"]
        panels.append(f'<section id="{case_id}"><h2>{escape(case["title"])}</h2><p>')
        if origin := case["origin"]:
            panels.append(f'<a href="{escape(origin)}">Pinned source</a> · ')
        panels.append(f'<a href="{case_id}/input.puml">Exact input</a></p>')
        java = case["java"]
        layout = {"ELK": "ELK", "source-default": "source settings"}.get(java.get("layout"), "syntax")
        label = f'Java PlantUML {renderer["version"]} ({renderer["build"]}) · {layout}'
        if conventional := java.get("conventional_image"):
            panels.append(f'<p><a href="{case_id}/{conventional}">Java source-settings SVG</a></p>')
        for run, compact in zip(case["diagrs"], evidence[case_id]["diagrs"], strict=True):
            grants = ", ".join(run.get("grants", [])) or "none"
            panels.append(f'<h3>{escape(run["id"].capitalize())} profile</h3>'
                          f'<p>Enabled input grants: <code>{escape(grants)}</code></p>')
            if elk := java.get("elk"):
                panels.append(f'<p>Java ELK failed. {escape(elk["message"])}</p>')
            preview = run["preview"]
            dimensions = [p["native_size"] for p in (java, preview) if "image" in p]
            if any(not all(math.isfinite(n) and n > 0 for n in size) for size in dimensions):
                raise ValueError(f"{case_id}: invalid native preview dimensions")
            bounds = [max(axis) for axis in zip(*dimensions)] if dimensions else None
            engine = preview.get("engine")
            diagrs_label = f'diagrs · {engine.upper() if engine == "elk" else engine}' if engine else "diagrs"
            panels.append('<div class="pair">')
            panels.extend(panel(case_id, label, java, bounds))
            panels.extend(panel(case_id, diagrs_label, preview, bounds, analysis=run))
            panels.append('</div>')
            for alias, kind in external.get(case_id, {}).get("focus", {}).items():
                actual = compact["model"]["focus"].get(alias, {})
                if not is_explicit_kind(actual, kind):
                    panels.append(f'<p>{escape(alias)} requires an explicit {escape(kind)} glyph. '
                                  f'diagrs model has {escape(str(actual.get("kind", "no element")))}'
                                  f'{" (implicit)" if actual.get("implicit") else ""}.</p>')
            if compact.get("matches_plain_participant_svg") and case_id != "shape-seq-participant":
                panels.append('<p>diagrs renders the same head and footbox as the plain participant.</p>')
            if case_id.startswith("shape-") and compact["model"]["focus"].get("X", {}).get("implicit"):
                panels.append('<p>diagrs inferred X from the relation. The authored glyph is absent.</p>')
            if java.get("type") == "DESCRIPTION" and run["family"] != "diagrs.structural":
                panels.append('<p>Family mismatch. Structural routing comparisons are unavailable.</p>')
            if diagnostics := run.get("diagnostics"):
                messages = "".join(f'<li>{escape(d["kind"])} · {escape(d["message"])}</li>' for d in diagnostics)
                panels.append(f'<details><summary>Analysis diagnostics ({len(diagnostics)})</summary>'
                              f'<ul>{messages}</ul></details>')
            panels.append(f'<p><a href="{case_id}/{run["id"]}-observation.json">Analysis and diagnostics</a></p>')
            panels.append('<details><summary>Java and diagrs evidence</summary><pre>'
                          + escape(json.dumps({"java": evidence[case_id]["java"], "diagrs": compact},
                                              ensure_ascii=False, indent=2)) + '</pre></details>')
        panels.append('</section>')
    panels.append('</main>')
    return "\n".join(panels) + "\n"


class GalleryLinks(HTMLParser):
    def __init__(self):
        super().__init__()
        self.targets = set()

    def handle_starttag(self, tag, attrs):
        self.targets.update(value for key, value in attrs if key in {"href", "src"} and value)


def write_gallery(output, report, evidence, catalog):
    html = gallery(report["cases"], evidence["cases"], catalog, report["diagrs_revision"], report["renderer"],
                   include_audit=(output / "visual-audit/index.html").is_file())
    links = GalleryLinks()
    links.feed(html)
    for target in sorted(links.targets):
        url = urlsplit(target)
        if url.scheme or url.netloc:
            continue
        path = (output / unquote(url.path)).resolve()
        if not path.is_relative_to(output) or not path.is_file():
            raise ValueError(f"invalid or missing gallery asset: {target}")
    with TemporaryDirectory(dir=output) as directory:
        page = Path(directory) / "index.html"
        page.write_text(html, encoding="utf-8")
        page.replace(output / "index.html")


def write_json(path, data):
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def local_directory(path):
    path = path.resolve()
    if path == publish.ROOT or path.is_relative_to(publish.ROOT):
        raise ValueError(f"{path}: use a directory outside the checkout for local-only evidence")
    path.mkdir(parents=True, exist_ok=True)
    return path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jar", type=Path)
    parser.add_argument("--output", type=Path, help="empty directory outside the checkout")
    parser.add_argument("--rebuild-html", type=Path, metavar="DIRECTORY",
                        help="replace only HTML from a recorded report and snapshot")
    parser.add_argument("--cache", type=Path, help="external sources directory (SHA-256.puml names)")
    parser.add_argument("--fetch", action="store_true", help="download only the catalog's pinned sources")
    parser.add_argument("--suite", choices=["all", "external", "shapes"], default="all")
    parser.add_argument("--stress", action="store_true", help="include the enterprise fixture")
    parser.add_argument("--check", action="store_true", help="compare selected observations with the reviewed snapshot")
    args = parser.parse_args()
    catalog = publish.read_json(CATALOG)
    if args.rebuild_html:
        if any((args.jar, args.output, args.cache, args.fetch, args.stress, args.check, args.suite != "all")):
            parser.error("--rebuild-html must be used on its own")
        output = args.rebuild_html.resolve()
        if output.is_relative_to(publish.ROOT):
            parser.error("--rebuild-html requires a local gallery outside the checkout")
        report = publish.read_json(output / "report.json")
        evidence = publish.read_json(output / "snapshot.json")
        if any(report[key] != evidence[key] for key in ("renderer", "toolchain", "diagrs_revision")):
            raise ValueError("the report and snapshot describe different captures")
        write_gallery(output, report, evidence, catalog)
        print(f"Rebuilt {output / 'index.html'}")
        return
    if args.jar is None or args.output is None:
        parser.error("--jar and --output are required for replay")
    if args.suite != "shapes" and args.cache is None:
        parser.error("--cache is required for external cases")
    if args.suite == "shapes" and (args.fetch or args.stress):
        parser.error("--fetch and --stress apply to external cases")
    output = local_directory(args.output)
    if any(output.iterdir()):
        parser.error("--output must be empty")
    java = publish.BASELINE.java_command(args.jar.resolve())
    entries = []
    if args.suite != "shapes":
        cache = local_directory(args.cache)
        for case in catalog["external"]:
            stress = case.get("stress", False)
            if stress and not args.stress:
                continue
            data, origin = external_source(case, catalog, cache, args.fetch)
            entries.append((case["id"], case["title"], data, origin, case["runs"],
                            case.get("routing", False), stress))
    if args.suite != "external":
        for case_id, title, source in shape_inputs(catalog["shapes"]):
            data = f"@startuml\n{source}\n@enduml\n".encode()
            entries.append((case_id, title, data, None, [{"id": "default", "grants": []}], False, False))

    executable = publish.build("plantuml", True)
    def run(entry):
        try:
            return run_case(java, executable, output, entry)
        except (ValueError, KeyError, OSError, subprocess.SubprocessError, ElementTree.ParseError) as error:
            raise ValueError(f"{entry[0]}: {error}") from error

    with ThreadPoolExecutor(max_workers=4) as pool:
        results = list(pool.map(run, entries))
    evidence = snapshot(results, catalog, output)
    identity = upstream.renderer_identity(publish.BASELINE)
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=publish.ROOT, text=True).strip()
    marks = {"renderer": identity, "toolchain": upstream.toolchain(java),
             "diagrs_revision": revision, "cases": evidence}
    report = {**marks, "cases": results}
    write_json(output / "report.json", report)
    write_json(output / "snapshot.json", marks)
    write_gallery(output, report, marks, catalog)
    if args.check:
        expected = publish.read_json(BASELINE)
        if expected["renderer"] != identity or expected["toolchain"] != marks["toolchain"]:
            raise ValueError("use the baseline Java, Graphviz and host platform to compare the snapshot")
        selected = {
            case: record for case, record in expected["cases"].items()
            if (args.suite != "shapes" or case.startswith("shape-"))
            and (args.suite != "external" or not case.startswith("shape-"))
            and (args.stress or not record["stress"])
        }
        changed = sorted(case for case in evidence.keys() | selected.keys()
                         if evidence.get(case) != selected.get(case))
        if changed:
            raise ValueError("acceptance observations changed: " + ", ".join(changed))
    print(f"Recorded {len(results)} cases in {output / 'index.html'}")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, subprocess.SubprocessError) as error:
        sys.exit(str(error))
