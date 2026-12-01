"""Capture and validate local bpmn-js gallery evidence."""
import hashlib
from html import unescape
import json
import math
from pathlib import Path
import platform
import re
import subprocess
from tempfile import TemporaryDirectory
from xml.etree import ElementTree

MANIFEST = "bpmn-js-previews.json"
VERSION = "18.31.1"
BUNDLE_SHA256 = "3e86176f1be59ab1d7fb052d4bf458b93af598e7e80f2c7742ad37da98bf4733"
BUNDLE_PACKAGE = f"https://registry.npmjs.org/bpmn-js/-/bpmn-js-{VERSION}.tgz"
RENDERER = {"name": "bpmn-js", "version": VERSION, "bundle_sha256": BUNDLE_SHA256,
            "package": BUNDLE_PACKAGE}
SVG = "{http://www.w3.org/2000/svg}"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def asset_name(case, index):
    return f"{case['id']}-block-{index}-bpmn-js.svg"


def facts(case, fixture_path):
    return {
        "fixture": case["input"]["file"],
        "sha256": digest(fixture_path(case["input"]["file"]).read_bytes()),
        "views": [preview.get("view") for preview in case["previews"]],
    }


def svg_dimensions(data):
    svg = ElementTree.fromstring(data)
    if svg.tag != SVG + "svg":
        raise ValueError("preview is missing an SVG root")
    view_box = tuple(map(float, svg.attrib["viewBox"].split()))
    if (len(view_box) != 4 or not all(math.isfinite(n) for n in view_box)
            or not all(n > 0 for n in view_box[2:])):
        raise ValueError("preview requires a finite viewBox with positive dimensions")
    return view_box[2:]


def normalized_svg(svg):
    # Keep the SVG element. The XML prolog points to a legacy external DTD.
    svg = svg[svg.index("<svg"):]
    # bpmn-js allocates random IDs for arrow markers. Renumber their definitions
    # and references together so each replay retains the same geometry and paint.
    marker_ids = {
        marker: f"marker-{index}"
        for index, marker in enumerate(re.findall(r'<marker\b[^>]*\bid="([^"]+)"', svg), 1)
    }
    return re.sub(
        r'(?<= id=")marker-[a-z0-9]+(?=")|(?<=url\(\'#)marker-[a-z0-9]+(?=\'\))',
        lambda match: marker_ids.get(match[0], match[0]), svg,
    ).encode("utf-8")


def recorded_assets(output, case, expected, entry):
    results = entry["results"]
    if {key: value for key, value in entry.items() if key != "results"} != expected:
        raise ValueError("BPMN fixture or view selection changed; refresh bpmn-js evidence")
    assets = {}
    for index, (preview, result) in enumerate(zip(case["previews"], results, strict=True), 1):
        if result["status"] == "accepted" and "engine" in preview:
            name = asset_name(case, index)
            data = (output / name).read_bytes()
            if digest(data) != result["svg_sha256"]:
                raise ValueError(f"{name}: bpmn-js preview digest changed")
            svg_dimensions(data)
            assets[name] = data
        elif (result["status"] != "unavailable" or preview.get("unavailable") != "no-authored-view"
              or result.get("message") != "no diagram to display"):
            raise ValueError(f"Unexpected bpmn-js outcome for preview {index}: {result}")
    return results, assets


def capture(chrome, bundle, cases, fixture_path):
    """Call importXML and saveSVG in Chrome using the immutable local viewer bundle."""
    bundle_bytes = bundle.read_bytes()
    if digest(bundle_bytes) != BUNDLE_SHA256:
        raise ValueError(f"Expected bpmn-js {VERSION} viewer bundle with SHA-256 {BUNDLE_SHA256}")
    plans = []
    for case in cases:
        xml = fixture_path(case["input"]["file"]).read_bytes().decode("utf-8")
        plans.extend({"xml": xml, "view": preview.get("view")} for preview in case["previews"])
    requests = json.dumps(plans).replace("<", r"\u003c")

    with TemporaryDirectory(prefix="diagrs-bpmn-oracle-") as directory:
        root = Path(directory)
        (root / "viewer.js").write_bytes(bundle_bytes)
        page = root / "index.html"
        page.write_text(f"""<!doctype html>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self' 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'none'">
<div id="canvas"></div><pre id="result"></pre>
<script src="viewer.js"></script>
<script>
(async () => {{
    const results = [];
    for (const {{ xml, view }} of {requests}) {{
        const viewer = new BpmnJS({{ container: '#canvas' }});
        try {{
            try {{
                await viewer.importXML(xml, view ?? undefined);
            }} catch (error) {{
                results.push({{ unavailable: error.message }});
                continue;
            }}
            const {{ svg }} = await viewer.saveSVG();
            results.push({{ svg }});
        }} finally {{
            viewer.destroy();
        }}
    }}
    document.querySelector('#result').textContent = JSON.stringify(results);
}})();
</script>
""", encoding="utf-8")
        result = subprocess.run(
            [str(chrome), "--headless", "--no-first-run", "--disable-background-networking",
             "--disable-component-update", "--disable-sync", "--allow-file-access-from-files",
             f"--user-data-dir={root / 'profile'}", "--virtual-time-budget=5000", "--dump-dom", page.as_uri()],
            check=True, capture_output=True, timeout=30,
        )
        match = re.search(rb'<pre id="result">(.*?)</pre>', result.stdout, re.S)
        if not match or not match[1]:
            raise ValueError("Chrome did not return bpmn-js results")
        rows = iter(json.loads(unescape(match[1].decode("utf-8"))))

    manifest = {
        "schema_version": 1,
        "renderer": RENDERER,
        "toolchain": {"browser": subprocess.check_output([chrome, "--version"], text=True).strip(),
                      "platform": platform.platform()},
        "cases": {},
    }
    assets = {}
    for case in cases:
        results = []
        for index, preview in enumerate(case["previews"], 1):
            row = next(rows)
            if "svg" in row:
                if "engine" not in preview:
                    raise ValueError(f"{case['id']}: bpmn-js unexpectedly rendered preview {index}")
                data = normalized_svg(row["svg"])
                svg_dimensions(data)
                assets[asset_name(case, index)] = data
                results.append({"status": "accepted", "svg_sha256": digest(data)})
            elif (preview.get("unavailable") == "no-authored-view"
                  and row.get("unavailable") == "no diagram to display"):
                results.append({"status": "unavailable", "message": row["unavailable"]})
            else:
                raise ValueError(f"{case['id']}: bpmn-js failed: {row}")
        manifest["cases"][case["id"]] = {**facts(case, fixture_path), "results": results}
    return manifest, assets
