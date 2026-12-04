#!/usr/bin/env python3
"""Compare equivalent public fixture properties against the pinned Go D2 CLI."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import xml.etree.ElementTree as ET


def go_geometry(path):
    outer = ET.parse(path).getroot()
    elements = list(outer.iter())
    root = next(element for element in elements if "viewBox" in element.attrib)
    routes = [element for element in elements
              if element.tag.endswith("}path") and "connection" in element.get("class", "").split()]
    texts = sorted("".join(element.itertext()) for element in elements
                   if element.tag.endswith("}text") and "".join(element.itertext()).strip())
    return {
        "viewport": root.attrib["viewBox"],
        "shapes": sum(element.get("class") == "shape" for element in elements),
        "routes": len(routes),
        "heads": [sum(element.get(f"marker-{end}") is not None for element in routes)
                  for end in ("start", "end")],
        "labels": texts,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("manifest", type=Path, help="pinned Rust reference-manifest.json")
    parser.add_argument("platform", help="release platform key in the reference manifest")
    parser.add_argument("gallery", type=Path, help="native harness gallery directory")
    args = parser.parse_args()
    manifest = json.loads(args.manifest.read_text())
    version = subprocess.check_output([args.binary.resolve(), "--version"], text=True).strip()
    digest = sha256(args.binary.read_bytes()).hexdigest()
    assert version == "v0.10.1" and digest == manifest["releases"][args.platform]["binary_sha256"]
    output = args.gallery / "go-oracle"
    output.mkdir(exist_ok=True)
    rust_runs = {fixture["fixture"]: fixture["runs"] for fixture in
                 json.loads((args.gallery / "runs.json").read_text())}
    receipts = {"version": version, "binary_sha256": digest, "fixtures": {}}
    expected = {
        "fan": (6, 5, [0, 5], {"Hub", "Feed A", "Feed B", "Feed C", "Sink A", "Sink B"}),
        "styles": (6, 6, [1, 5], {
            "Intake", "Reader", "Input caption", "Storage", "Retry queue", "Worker",
            "read request", "write record", "retry / ack", "compact", "resubmit",
        }),
    }
    for fixture, (nodes, edges, heads, labels) in expected.items():
        source = Path(__file__).parent / "fixtures" / f"{fixture}.d2"
        paths = {key: output / f"{fixture}-{key}.svg" for key in ("default", "1", "2", "3", "1-2-3")}
        for key, path in paths.items():
            seed = [] if key == "default" else [f"--tala-seeds={key.replace('-', ',')}"]
            subprocess.run([args.binary.resolve(), "--layout=tala", *seed, source, path], check=True)
        assert paths["default"].read_bytes() == paths["1-2-3"].read_bytes()
        go = go_geometry(paths["default"])
        assert (go["shapes"], go["routes"], go["heads"], set(go["labels"])) == (nodes, edges, heads, labels)
        rust = {}
        for run in rust_runs[fixture]:
            if run["variant"] not in {"tala-enriched", "tala-enriched-three", "hybrid-enriched"}:
                continue
            geometry = run["geometry"]
            assert (len(geometry["nodes"]), len(geometry["edges"])) == (nodes, edges)
            assert sum(edge["label"] is not None for edge in geometry["edges"]) == len(labels) - nodes
            rust[run["variant"]] = {
                "viewport": run["canvas"],
                "selected_seed": run["tala_report"]["selected_seed"],
                "candidates": [c["seed"] for c in run["tala_report"]["candidates"]],
            }
        winner = [int(key) for key in ("1", "2", "3")
                  if paths[key].read_bytes() == paths["default"].read_bytes()]
        receipts["fixtures"][fixture] = {
            "go": go, "go_matching_single_seed_svgs": winner, "rust": rust,
        }

    (output / "comparison.json").write_text(json.dumps(receipts, indent=2) + "\n")


if __name__ == "__main__":
    main()
