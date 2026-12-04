#!/usr/bin/env python3
"""Measure layout geometry and generate a local, common-scale comparison."""
import argparse
from html import escape
from itertools import combinations
import json
import math
from pathlib import Path
import shutil
from statistics import median
import xml.etree.ElementTree as ET

NAMES = {
    "elk": "PlantUML ELK", "dot": "Rust DOT", "tala": "Full TALA · minimal · seed 1",
    "tala-enriched": "Full TALA · enriched · seed 1",
    "tala-enriched-three": "Full TALA · enriched · seeds 1–3",
    "hybrid": "ELK + TALA · minimal", "hybrid-enriched": "ELK + TALA · enriched",
    "hybrid-selected": "ELK + TALA · selected routes", "baseline": "Optional baseline",
}
EPS = 1e-6


def turn(a, b, c):
    return (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])


def crosses(a, b, c, d):
    if (max(a[0], b[0]) < min(c[0], d[0]) or max(c[0], d[0]) < min(a[0], b[0])
            or max(a[1], b[1]) < min(c[1], d[1]) or max(c[1], d[1]) < min(a[1], b[1])):
        return False

    def opposite(x, y):
        return min(x, y) < -EPS and max(x, y) > EPS

    return opposite(turn(a, b, c), turn(a, b, d)) and opposite(turn(c, d, a), turn(c, d, b))


def angle(a, b, c):
    u = (b[0] - a[0], b[1] - a[1])
    v = (c[0] - b[0], c[1] - b[1])
    return abs(math.atan2(u[0] * v[1] - u[1] * v[0], u[0] * v[0] + u[1] * v[1]))


def rect_overlap(a, b):
    return (min(a[0] + a[2], b[0] + b[2]) - max(a[0], b[0]) > EPS
            and min(a[1] + a[3], b[1] + b[3]) - max(a[1], b[1]) > EPS)


def segment_enters(a, b, rect):
    # Clip the segment to the open interior of the rectangle.
    lo, hi = 0.0, 1.0
    for start, end, lower, span in zip(a, b, rect[:2], rect[2:]):
        upper = lower + span - EPS
        lower += EPS
        delta = end - start
        if abs(delta) < EPS:
            if not lower < start < upper:
                return False
            continue
        limits = sorted(((lower - start) / delta, (upper - start) / delta))
        lo, hi = max(lo, limits[0]), min(hi, limits[1])
        if lo >= hi:
            return False
    return True


def contains(outer, inner):
    return (outer[0] - EPS <= inner[0] and outer[1] - EPS <= inner[1]
            and outer[0] + outer[2] + EPS >= inner[0] + inner[2]
            and outer[1] + outer[3] + EPS >= inner[1] + inner[3])


def metrics(run):
    geometry = run["geometry"]
    nodes = {item["id"]: item for item in geometry["nodes"]}
    ports = {item["id"]: item for item in geometry["ports"]}
    edges = geometry["edges"]
    parents = {node["parent"] for node in nodes.values()}
    leaves = [node for node in nodes.values() if node["id"] not in parents]
    paths = [[p for i, p in enumerate(path) if i == 0 or math.dist(p, path[i - 1]) > EPS]
             for edge in edges for path in edge["paths"]]
    segments = {edge["id"]: [(a, b) for path in edge["paths"] for a, b in zip(path, path[1:])
                             if math.dist(a, b) > EPS] for edge in edges}
    labels = [(edge["id"], edge["label"]) for edge in edges if edge["label"] is not None]
    obstacle_labels = [label for node in nodes.values() for label in node["labels"]]
    note_boxes = [note["bounds"] for note in geometry["notes"]]
    endpoints = {
        edge["id"]: {ports.get(edge[key], {}).get("owner", edge[key]) for key in ("source", "target")}
        for edge in edges
    }
    anchor_errors = []
    for edge in edges:
        for index, key in enumerate(("source", "target")):
            if (port := ports.get(edge[key])) is not None:
                # The adapter's route tip can land on the square port face while
                # its anchor is stored at the square center or owner's border.
                anchor_errors.append(math.dist(edge["anchors"][index], port["anchor"]))
    return {
        "canvas": run["canvas"],
        "nodes": len(nodes), "ports": len(ports), "routes": len(edges), "labels": len(labels),
        "engine_placed_notes": len(note_boxes),
        "routes_entering_engine_placed_notes": sum(
            any(segment_enters(a, b, note) for note in note_boxes for a, b in pieces)
            for pieces in segments.values()),
        "labels_over_engine_placed_notes": sum(
            any(rect_overlap(label, note) for note in note_boxes) for _, label in labels),
        "sibling_box_overlaps": sum(
            a["parent"] == b["parent"] and rect_overlap(a["bounds"], b["bounds"])
            for a, b in combinations(nodes.values(), 2)),
        "turns": sum(angle(a, b, c) > math.pi / 12 for path in paths
                     for a, b, c in zip(path, path[1:], path[2:])),
        "route_length": sum(math.dist(a, b) for pieces in segments.values() for a, b in pieces),
        "crossings": sum(crosses(a, b, c, d) for left, right in combinations(segments.values(), 2)
                         for a, b in left for c, d in right),
        "escaped_children": sum(node["parent"] is not None and
                                not contains(nodes[node["parent"]]["bounds"], node["bounds"])
                                for node in nodes.values()),
        "label_pairs_overlapping": sum(rect_overlap(a, b) for (_, a), (_, b) in combinations(labels, 2)),
        "labels_over_node_text": sum(any(rect_overlap(label, other) for other in obstacle_labels)
                                     for _, label in labels),
        "labels_crossed_by_other_edges": sum(
            any(segment_enters(a, b, label) for other, pieces in segments.items()
                if other != owner for a, b in pieces) for owner, label in labels),
        "node_text_bands_crossed": sum(
            any(segment_enters(a, b, label) for pieces in segments.values() for a, b in pieces)
            for label in obstacle_labels),
        "routes_entering_unrelated_leaves": sum(
            any(segment_enters(a, b, node["bounds"]) for node in leaves
                if node["id"] not in endpoints[edge["id"]]
                for a, b in segments[edge["id"]]) for edge in edges),
        "port_tip_distances": anchor_errors,
        "max_frozen_delta": run["frozen_max_delta"],
        "median_ms": median(run["ms"]),
        "ms": run["ms"],
        "total_ms": run.get("total_ms"),
        "median_total_ms": median(run["total_ms"]) if "total_ms" in run else None,
        "tala_report": run.get("tala_report"),
        "imported_label_residuals_px": run.get("imported_label_residuals_px"),
        "png_scale": run["png_scale"],
        "native_raster_bytes": run["native_raster_bytes"],
        "repeat_matches": run["repeat_matches"],
        "matches_production": run.get("matches_production"),
        "warnings": run["warnings"],
        "errors": run["errors"],
    }


def card(run, stat):
    variant = escape(run["variant"])
    title = escape(NAMES[variant])
    if stat is None:
        return f'<article><h3>{title}</h3><p>{escape(run["error"])}</p></article>'
    svg = escape(run["svg"], quote=True)
    width, height = stat["canvas"]
    details = (
        f'{width:.0f} × {height:.0f} px · {stat["turns"]} turns · {stat["crossings"]} crossings · '
        f'{stat["median_ms"]:.2f} ms'
    )
    if stat["max_frozen_delta"] is not None:
        details += f' · frozen delta {stat["max_frozen_delta"]:g} px'
    if stat["median_total_ms"] is not None:
        details += f' increment / {stat["median_total_ms"]:.2f} ms total'
    report = stat["tala_report"]
    if report and not variant.startswith("hybrid"):
        seeds = ", ".join(str(candidate["seed"]) for candidate in report["candidates"])
        details += f' · seed {report["selected_seed"]} of {{{seeds}}}'
    warnings = "".join(f"<li>{escape(warning)}</li>" for warning in stat["warnings"])
    errors = "".join(f"<li>{escape(error)}</li>" for error in stat["errors"])
    flags = f'<details><summary>Diagnostics</summary><ul>{warnings}{errors}</ul></details>' if warnings or errors else ""
    png_label = "PNG" if stat["png_scale"] == 1 else f'PNG preview ({stat["png_scale"]:.1%})'
    files = f'<a href="{svg}">SVG</a> · <a href="{svg.removesuffix(".svg")}.png">{png_label}</a>'
    return (f'<article><h3>{title}</h3><p>{details} · {files}</p>{flags}'
            f'<div class="frame"><a href="{svg}"><img src="{svg}" alt="{title}" '
            f'style="--w:{width};--h:{height}" loading="lazy"></a></div></article>')


def baseline_card(directory, output, name):
    path = directory / f"{name}.svg"
    if not path.is_file():
        return ""
    root = ET.parse(path).getroot()
    _, _, width, height = map(float, root.attrib["viewBox"].replace(",", " ").split())
    copy = f"{name}-optional-baseline.svg"
    shutil.copyfile(path, output / copy)
    return (f'<article class="baseline" hidden><h3>Optional baseline</h3>'
            f'<p>{width:.0f} × {height:.0f} px · external reference</p><div class="frame">'
            f'<a href="{copy}"><img src="{copy}" alt="Optional baseline" '
            f'style="--w:{width};--h:{height}" loading="lazy"></a></div></article>')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--baseline", type=Path, help="directory of optional <fixture>.svg references")
    args = parser.parse_args()
    runs = json.loads((args.output / "runs.json").read_text())
    sections, summary = [], {}
    for fixture in runs:
        name = fixture["fixture"]
        stats = summary[name] = {}
        cards = []
        for run in fixture["runs"]:
            variant = run["variant"]
            stat = metrics(run) if "geometry" in run else None
            stats[variant] = stat if stat is not None else {
                "error": run["error"], "errors": run["errors"], "ms": run["ms"],
            }
            cards.append(card(run, stat))
        if args.baseline:
            cards.append(baseline_card(args.baseline, args.output, name))
        sections.append(f'<section><h2>{escape(name.title())}</h2><div class="strip">{"".join(cards)}</div></section>')
    (args.output / "metrics.json").write_text(json.dumps(summary, indent=2) + "\n")
    baselines = '<label><input id="baseline" type="checkbox"> Show external baseline</label>' if args.baseline else ""
    (args.output / "index.html").write_text(f"""<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Structural layout comparison</title>
<style>
:root {{ --scale:.55; font: 16px system-ui; color:#213042; background:#f3f5f9 }}
body {{ margin: 0 }}
header {{ position: sticky; top:0; z-index:1; padding: 1rem 2rem; background:#fff; border-bottom:1px solid #cad3df }}
h1 {{ margin:0 0 .6rem; font-size:1.55rem }}
label {{ margin-right:1rem }}
output {{ font-variant-numeric:tabular-nums }}
section {{ padding:.4rem 2rem 1rem }}
.strip {{ display:grid; grid-auto-flow:column; grid-auto-columns:minmax(320px, 1fr);
          gap:1rem; overflow-x:auto; padding-bottom:.8rem }}
article {{ padding:.7rem; background:white; border:1px solid #cad3df; border-radius:.45rem }}
article h3 {{ font-size:1rem; margin:.2rem 0 }}
article p, details {{ color:#43536a; font-size:.84rem }}
.frame {{ overflow:auto; height: min(60vh, 640px); background:#fafafa; border:1px solid #e0e5ed }}
img {{ display:block; width:calc(var(--w) * var(--scale) * 1px); height:calc(var(--h) * var(--scale) * 1px);
       max-width:none; background:white }}
</style>
<header><h1>Structural layout comparison</h1>
<label>Common scale <input id="zoom" type="range" min="10" max="140" value="55"><output id="scale">55%</output></label>
{baselines} <a href="metrics.json">Metrics JSON</a></header>
<main>{"".join(sections)}</main>
<script>
document.querySelector("#zoom").addEventListener("input", (event) => {{
  document.documentElement.style.setProperty("--scale", event.target.value / 100);
  document.querySelector("#scale").value = event.target.value + "%";
}});
document.querySelector("#baseline")?.addEventListener("change", (event) => {{
  document.querySelectorAll(".baseline").forEach((card) => card.hidden = !event.target.checked);
}});
</script>
</html>
""", encoding="utf-8")


if __name__ == "__main__":
    main()
