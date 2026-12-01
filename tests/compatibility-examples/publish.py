# /// script
# requires-python = ">=3.10"
# dependencies = ["jsonschema==4.25.1"]
# ///

"""Check public consumer observations and publish compatibility pages."""
import argparse
from html import escape
import importlib.util
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess
from string import Template
import sys
from urllib.parse import quote, unquote, urlsplit
from xml.etree import ElementTree

from jsonschema import Draft202012Validator, ValidationError

sys.dont_write_bytecode = True
import bpmn_oracle
import upstream

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DOCS = ROOT / "docs/compatibility"
OUTPUT = DOCS / "examples"
OBSERVERS = {
    "plantuml": ("pipeline-consumer", "compatibility_observe", "render,sequence-render,activity-render,uml-render,data-render"),
    "bpmn": ("bpmn-consumer", "bpmn_compatibility_observe", "render"),
}


def load_baseline():
    spec = importlib.util.spec_from_file_location(
        "plantuml_baseline", HERE.parent / "plantuml-baseline/check.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


BASELINE = load_baseline()
fact_differences = BASELINE.fact_differences


def read_json(path):
    return json.loads(path.read_bytes())


SCHEMA = Draft202012Validator(read_json(HERE / "case.schema.json"))


def fixture_path(name):
    relative = PurePosixPath(name)
    if relative.is_absolute() or ".." in relative.parts or str(relative) != name:
        raise ValueError(f"expected a repository-relative file: {name}")
    path = (ROOT / relative).resolve()
    if not path.is_relative_to(ROOT) or not path.is_file():
        raise ValueError(f"invalid repository file: {name}")
    return path


def source_file(name, path):
    return {"name": name, "text": fixture_path(path).read_bytes().decode("utf-8")}


def pointer(value, path):
    if path == "":
        return value
    if not path.startswith("/"):
        raise ValueError(f"invalid JSON pointer: {path!r}")
    for key in path[1:].split("/"):
        key = key.replace("~1", "/").replace("~0", "~")
        if isinstance(value, list):
            if not re.fullmatch(r"0|[1-9][0-9]*", key):
                raise ValueError(f"invalid array index in {path}")
            key = int(key)
        try:
            value = value[key]
        except (IndexError, KeyError, TypeError) as error:
            raise ValueError(f"missing observation or expected fact at {path}") from error
    return value


def project(expected, actual):
    """Show the observed portion that passed the corpus subset comparator."""
    if isinstance(expected, dict) and expected:
        return {key: project(value, actual[key]) for key, value in expected.items()}
    if isinstance(expected, list):
        return [project(value, observed) for value, observed in zip(expected, actual)]
    return actual


def load_case(path):
    case = read_json(path)
    SCHEMA.validate(case)
    if case["id"] != path.stem:
        raise ValueError("case ID must match its filename")
    names = set()
    for entry in [case["input"], *case.get("resources", []), *case.get("image_resources", []), *case.get("bundled_sources", [])]:
        name = PurePosixPath(entry["name"])
        identity = entry["name"]
        url = urlsplit(identity)
        remote = url.scheme in ("http", "https") and url.netloc and not url.fragment
        if not remote and (name.is_absolute() or ".." in name.parts or str(name) != identity or name == PurePosixPath(".")):
            raise ValueError(f"invalid source identity: {identity}")
        if name in names:
            raise ValueError(f"duplicate source identity: {name}")
        names.add(name)
        fixture_path(entry["file"])
    if "upstream" in case:
        fixture_path(case["upstream"])
    for assertion in case["assertions"]:
        if "from" in assertion:
            fixture_path(assertion["from"]["file"])
    return case


def build(notation, with_svg):
    package, example, features = OBSERVERS[notation]
    command = ["cargo", "build", "--locked", "-p", package, "--example", example,
               "--message-format=json"]
    if with_svg:
        command.extend(["--features", features])
    result = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE)
    executable = None
    for line in result.stdout.splitlines():
        message = json.loads(line)
        if message["reason"] == "compiler-message":
            print(message["message"]["rendered"] or message["message"]["message"],
                  file=sys.stderr, end="")
        if message["reason"] == "compiler-artifact" and message["target"]["name"] == example:
            executable = message["executable"]
    result.check_returncode()
    if not executable:
        raise ValueError("Cargo did not report the example executable")
    return executable


def svg_facts(svg):
    namespace = {"svg": "http://www.w3.org/2000/svg"}
    return {
        "labels": [
            {"text": title.text, "fill": group.get("fill")}
            for group in svg.findall(".//svg:g[@fill]", namespace)
            for title in group.findall("svg:g/svg:title", namespace)
        ],
        "links": [anchor.get("href") for anchor in svg.findall(".//svg:a[@href]", namespace)],
        "box_fills": [box.get("fill") for box in svg.findall(".//svg:rect[@fill]", namespace)],
        "path_fills": sorted({
            path.get("fill") for path in svg.findall(".//svg:path[@fill]", namespace)
            if path.get("fill") != "none"
        }),
        "path_strokes": sorted({
            path.get("stroke") for path in svg.findall(".//svg:path[@stroke]", namespace)
            if path.get("stroke") != "none"
        }),
    }


def run_case(executable, case, with_svg):
    def contents(entry):
        return source_file(entry["name"], entry["file"])

    request = {
        "source": contents(case["input"]),
        "resources": [contents(entry) for entry in case.get("resources", [])],
        "image_resources": [
            {"name": entry["name"], "bytes": list(fixture_path(entry["file"]).read_bytes())}
            for entry in case.get("image_resources", [])
        ],
        "permissions": case.get("permissions", []),
        "with_svg": with_svg,
        "png_blocks": [index for index, preview in enumerate(case["previews"], 1) if preview.get("png")],
    }
    if case["notation"] == "bpmn":
        request["view"] = case["previews"][0].get("view")
    result = subprocess.run([executable], input=json.dumps(request).encode(), capture_output=True)
    if result.returncode:
        raise ValueError(f"consumer exited {result.returncode}: {result.stderr.decode().strip()}")
    observed = json.loads(result.stdout)
    bundled = sorted(
        (contents(entry) for entry in case.get("bundled_sources", [])),
        key=lambda entry: entry["name"],
    )
    if bundled != observed["bundled_sources"]:
        raise ValueError("bundled source identities or bytes differ from the resolved snapshots")
    verified = []
    for assertion in case["assertions"]:
        location = assertion["at"]
        actual = pointer(observed, location)
        reference = assertion.get("from")
        if reference:
            expected = pointer(read_json(fixture_path(reference["file"])), reference["at"])
            differences = list(fact_differences(expected, actual, location))
        elif "matches" in assertion:
            expected = assertion["matches"]
            differences = list(fact_differences(expected, actual, location))
        else:
            expected = assertion["equals"]
            differences = list(fact_differences(expected, actual, location))
            if not differences and expected != actual:
                differences = [f"{location}: expected {expected!r}, got {actual!r}"]
        if differences:
            raise ValueError(f"{assertion['label']}: " + "\n".join(differences))
        verified.append((assertion, project(expected, actual)))
    if observed["block_count"] != len(case["previews"]):
        raise ValueError("the preview plan must cover every observed block")
    if with_svg:
        if len(observed["previews"]) != len(case["previews"]):
            raise ValueError("consumer did not report a preview result for every block")
        for index, (expected, actual) in enumerate(zip(case["previews"], observed["previews"]), 1):
            expectations = {key: value for key, value in expected.items() if key not in {"png", "svg_facts"}}
            differences = list(fact_differences(expectations, actual, f"Block {index} preview"))
            if expected.get("png") != (True if "png" in actual else None):
                differences.append(f"PNG block {index}: preview did not match the output plan")
            if "png" in actual and not bytes(actual["png"]).startswith(b"\x89PNG\r\n\x1a\n"):
                differences.append(f"PNG block {index}: invalid signature")
            if differences:
                raise ValueError("\n".join(differences))
            if "engine" in expected:
                svg = ElementTree.fromstring(actual["svg"])
                if svg.tag != "{http://www.w3.org/2000/svg}svg" or not len(svg):
                    raise ValueError(f"SVG block {index}: export did not return a populated SVG")
                if "svg_facts" in expected:
                    facts = svg_facts(svg)
                    differences = list(fact_differences(expected["svg_facts"], facts, f"SVG block {index}"))
                    if differences:
                        raise ValueError("\n".join(differences))
                    actual["verified_svg_facts"] = project(expected["svg_facts"], facts)
    return observed, verified


def link(path):
    return quote(Path(os.path.relpath(fixture_path(path), OUTPUT)).as_posix())


def fence(value, language):
    width = max((len(run) for run in re.findall(r"`+", value)), default=0) + 1
    marker = "`" * max(3, width)
    newline = "" if value.endswith("\n") else "\n"
    return f"{marker}{language}\n{value}{newline}{marker}"


def image_name(case, index, extension="svg"):
    return f"{case['id']}-block-{index}.{extension}"


def describe_diagnostic(diagnostic):
    location = diagnostic["source_span"]
    where = (f" at `{location['file']}:{location['start_byte']}..{location['end_byte']}`"
             if location else "")
    command = diagnostic["command"]
    excerpt = f" Authored command `{command}`." if command and "\n" not in command and "`" not in command else ""
    message = diagnostic["message"]
    if not message.endswith((".", "!", "?")):
        message += "."
    return f"- `{diagnostic['kind']}`{where}. {message}{excerpt}"


def structural_comparison(case, index, reference):
    """Choose the ELK result and any distinct secondary Java reference."""
    if reference.get("type") not in ("DESCRIPTION", "CLASS"):
        return None
    conventional = upstream.asset_name(case, index)
    elk = reference["elk"]
    if elk["status"] == "crashed":
        return None, f"ELK rendering failed. {elk['message']}", conventional
    if elk["svg_sha256"] == reference["svg_sha256"]:
        return conventional, "Identical to the authored reference.", None
    return upstream.elk_asset_name(case, index), "", conventional


def markdown(case, observed, verified, references, diagrs_version, references_use_snapshots):
    is_bpmn = case["notation"] == "bpmn"
    matrix = "[BPMN support matrix](../bpmn.md)" if is_bpmn else "[PlantUML support matrix](../plantuml.md)"
    parts = [
        f"# {case['title']}",
        f"{matrix} · [Example index](README.md)",
        case["description"],
        "## Input",
    ]
    grants = case.get("permissions", [])
    parts.append("Enabled input grants are " + ", ".join(f"`{grant}`" for grant in grants) + "."
                 if grants else "Uses default input permissions (all grants off).")
    for entry in [case["input"], *case.get("resources", [])]:
        contents = source_file(entry["name"], entry["file"])["text"]
        parts.extend([f"[`{entry['name']}`]({link(entry['file'])})", fence(contents, "text")])

    for entry in case.get("image_resources", []):
        parts.append(f"Image snapshot [`{entry['name']}`]({link(entry['file'])}).")
    if bundled := case.get("bundled_sources"):
        links = ", ".join(f"[`{entry['name']}`]({link(entry['file'])})" for entry in bundled)
        parts.append(f"Bundled input files are {links}.")
    parts.append("## Rendered comparison")
    if is_bpmn:
        parts.append(f"See [bpmn-js reference provenance]({bpmn_oracle.MANIFEST}) for fixture digests, "
                     "the pinned viewer bundle and browser environment.")
    else:
        parts.append(f"See [reference provenance]({upstream.MANIFEST}) for fixture digests, "
                     "the pinned JAR and rendering environment. The two renderers can use "
                     "different orientations and geometry.")
    for index, preview in enumerate(observed["previews"], 1):
        block = observed["blocks"][str(index)]
        partial = block["completeness"] != "Complete"
        reference = references[index - 1]
        structural = structural_comparison(case, index, reference)
        parts.append(f"### Block {index}")
        java = f"Java PlantUML {upstream.VERSION} ({upstream.BUILD})"
        if structural:
            elk_image, elk_status, conventional = structural
            parts.append(f"**{java} · ELK**")
        else:
            parts.append(f"**bpmn-js {bpmn_oracle.VERSION}**" if is_bpmn else f"**{java}**")
        if references_use_snapshots:
            parts.append("Offline reference using the declared URL snapshots.")
        if structural:
            if elk_image:
                parts.append(f"[![Java PlantUML ELK, {case['title']}, block {index}]({elk_image})]({elk_image})")
            if elk_status:
                parts.append(elk_status if elk_image else f"No image. {elk_status}")
        elif reference["status"] == "accepted":
            name = bpmn_oracle.asset_name(case, index) if is_bpmn else upstream.asset_name(case, index)
            renderer = "bpmn-js" if is_bpmn else "Java PlantUML"
            parts.append(f"[![{renderer}, {case['title']}, block {index}]({name})]({name})")
            if message := reference.get("render_diagnostic"):
                parts.append(f"Java reports a rendering diagnostic. {message}.")
        elif is_bpmn:
            parts.append(f"No image. bpmn-js reported `{reference['message']}`.")
        else:
            parts.append(f"No image. Java PlantUML rejected the input at oracle line "
                         f"{reference['line']}. {reference['message']}")

        parts.append(f"**diagrs {diagrs_version}**")
        if "svg" in preview:
            name = image_name(case, index)
            caption = "Partial preview" if partial else "Preview"
            parts += [
                (f"{caption} of diagram `{preview['diagram_id']}`, plane `{preview['plane_id']}`."
                 if is_bpmn else f"{caption} (`{preview['engine']}` layout)"),
                f"[![diagrs, {case['title']}, block {index}]({name})]({name})",
            ]
            if "png" in preview:
                parts.append(f"[PNG export]({image_name(case, index, 'png')})")
            if "verified_svg_facts" in preview:
                parts.append("<details>\n<summary>Verified SVG observations</summary>")
                parts.append(fence(json.dumps(preview["verified_svg_facts"], ensure_ascii=False, indent=2), "json"))
                parts.append("</details>")
            if partial:
                parts.append("The SVG shows the surviving model. See diagnostics below.")
        elif preview["unavailable"] == "no-render-pipeline":
            parts.append("No image. This family has no rendering pipeline.")
        elif preview["unavailable"] == "no-authored-view":
            parts.append(f"No image. {preview['message']}")
        else:
            parts.append("No image. Analysis returned no family model.")
        if block["diagnostics"]:
            parts.append("\n".join(map(describe_diagnostic, block["diagnostics"])))
        if structural and conventional:
            parts += [
                f"**{java} · Conventional**",
                f"[![Java PlantUML, {case['title']}, block {index}]({conventional})]({conventional})",
            ]
    parts.append("<details>\n<summary>Verified analysis observations</summary>")
    parts.append("## Observed diagrs analysis")
    for index, block in observed["blocks"].items():
        family = f"`{block['family']}`" if block["family"] else "no family model"
        parts.append(f"- Block {index} is **{block['completeness']}** with {family} and "
                     f"{len(block['diagnostics'])} diagnostic(s).")
    parts.append("Source locations use zero-based UTF-8 byte ranges with an exclusive end.")
    for assertion, actual in verified:
        parts.append(f"### {assertion['label']}")
        if "from" in assertion:
            parts.append(f"[Reviewed corpus facts]({link(assertion['from']['file'])})")
        parts.append(fence(json.dumps(actual, ensure_ascii=False, indent=2), "json"))

    parts.append("</details>")
    if "upstream" in case:
        syntax_oracle = read_json(fixture_path(case["upstream"]))
        parts += [
            "## Reviewed upstream syntax",
            f"The [recorded Java PlantUML {syntax_oracle['java_version']} syntax oracle]"
            f"({link(case['upstream'])}) checked the upstream fixture. "
            "The diagrs observations above were generated independently.",
            "\n".join(java_outcome(index, block["java"])
                      for index, block in enumerate(syntax_oracle["blocks"], 1)),
        ]
    return "\n\n".join(parts) + "\n"


def java_outcome(index, result):
    if result["status"] == "accepted":
        return f"- Block {index} accepted as `{result['type']}`."
    return f"- Block {index} rejected at oracle line {result['line']}. {result['message']}"


def index_markdown(cases):
    entries = "\n".join(f"- [{case['title']}]({case['id']}.md)" for case in cases)
    return (
        "# Compatibility examples\n\n"
        "[View all previews side by side](index.html).\n\n"
        "Each example pairs the public diagrs API with a pinned upstream renderer. "
        f"See the PlantUML [support matrix](../plantuml.md) and [reference provenance]({upstream.MANIFEST}), "
        f"or the BPMN [support matrix](../bpmn.md) and [reference provenance]({bpmn_oracle.MANIFEST}). "
        "See the [case format and commands]"
        "(../../../tests/compatibility-examples/README.md) to reproduce the pages.\n\n"
        f"{entries}\n"
    )


def gallery_case(case, observed, references, reference_assets, diagrs_version):
    title = escape(case["title"])
    case_id = case["id"]
    search = escape(" ".join([case_id, case["title"], case["description"]]).lower())
    source = source_file(case["input"]["name"], case["input"]["file"])["text"]
    is_bpmn = case["notation"] == "bpmn"
    source_label = "BPMN XML" if is_bpmn else "PlantUML"
    parts = [
        f'<article id="{case_id}" data-search="{search}"><h2><a href="#{case_id}">{title}</a></h2>',
        f'<p>{escape(case["description"])}</p>',
        f'<details><summary>{source_label} source</summary><pre><code>{escape(source)}</code></pre></details>',
    ]
    for index, (preview, reference) in enumerate(zip(observed["previews"], references, strict=True), 1):
        block = observed["blocks"][str(index)]
        parts.append(f'<section class="sheet"><h3><span class="print-title">{title} · </span>'
                     f'Block {index}</h3><div class="pair">')
        structural = structural_comparison(case, index, reference)
        if structural:
            elk_image, elk_status, conventional = structural
            renderers = ["PlantUML · ELK", "diagrs"]
            if conventional:
                renderers.append("PlantUML · Conventional")
        else:
            renderers = ["bpmn-js" if is_bpmn else "PlantUML"]
            if "elk" in reference:
                renderers.append("PlantUML · ELK")
            renderers.append("diagrs")
        asset_names = ((bpmn_oracle.asset_name(case, index),) if is_bpmn else
                       (upstream.asset_name(case, index), upstream.elk_asset_name(case, index)))
        images = {name: data for name, data in reference_assets.items() if name in asset_names}
        if "svg" in preview:
            images[image_name(case, index)] = preview["svg"]
        sizes = {name: bpmn_oracle.svg_dimensions(data) for name, data in images.items()}
        for renderer in renderers:
            version = {"diagrs": diagrs_version, "bpmn-js": bpmn_oracle.VERSION}.get(renderer, upstream.VERSION)
            image = None
            status = ""
            if renderer == "bpmn-js":
                if reference["status"] == "accepted":
                    image = bpmn_oracle.asset_name(case, index)
                else:
                    status = f'bpmn-js reported “{reference["message"]}”.'
            elif renderer in ("PlantUML", "PlantUML · Conventional"):
                if reference["status"] == "accepted":
                    image = upstream.asset_name(case, index)
                    status = reference.get("render_diagnostic", "")
                else:
                    status = f'Oracle line {reference["line"]}. {reference["message"]}'
            elif renderer == "PlantUML · ELK":
                image, status = (elk_image, elk_status) if structural else (None, reference["elk"]["message"])
            elif "svg" in preview:
                image = image_name(case, index)
                status = "Partial preview" if block["completeness"] != "Complete" else ""
            elif preview["unavailable"] == "no-render-pipeline":
                status = "No rendering pipeline for this family."
            elif preview["unavailable"] == "no-authored-view":
                status = preview["message"]
            else:
                status = "Analysis returned no family model."
            parts.append(f'<figure><figcaption><strong>{renderer}</strong> {escape(version)}')
            if image:
                width, height = sizes[image]
                parts.append(f'<small title="Native SVG dimensions">{width:.0f} × {height:.0f}</small>')
            if image and status:
                parts.append(f'<small>{escape(status)}</small>')
            if renderer == "diagrs" and "png" in preview:
                parts.append(f'<a href="{image_name(case, index, "png")}">PNG</a>')
            parts.append('</figcaption>')
            if image:
                # All images of a block share a scale at any column width, including print.
                fraction = width / max(w for w, _ in sizes.values())
                aspect = width / max(h for _, h in sizes.values())
                style = f"--column:{fraction * 100:.5f}%;--screen:{66 * aspect:.5f}vh;--print:{220 * aspect:.5f}mm"
                parts.append(f'<a class="preview" href="{image}"><img loading="lazy" src="{image}" '
                             f'style="{style}" alt="{renderer} · {title} · block {index}"></a>')
            else:
                parts.append(f'<p>{escape(status)}</p>')
            if renderer == "diagrs" and block["diagnostics"]:
                messages = "".join(f'<li>{escape(d["kind"])} · {escape(d["message"])}</li>'
                                   for d in block["diagnostics"])
                parts.append(f'<details><summary>Diagnostics ({len(block["diagnostics"])})</summary>'
                             f'<ul>{messages}</ul></details>')
            parts.append('</figure>')
        parts.append('</div></section>')
    parts.append(f'<footer><a href="{case_id}.md">Case details and verified observations</a></footer></article>')
    return "\n".join(parts)


def load_manifest(path):
    manifest = read_json(path)
    if manifest["schema_version"] != 1 or manifest["renderer"] != upstream.renderer_identity(BASELINE):
        raise ValueError(f"{path}: evidence does not use the pinned baseline")
    toolchain = manifest.get("toolchain")
    if not isinstance(toolchain, dict) or any(
        not isinstance(toolchain.get(key), str) or not toolchain[key].strip()
        for key in ("platform", "java", "graphviz")
    ):
        raise ValueError(f"{path}: missing upstream toolchain provenance")
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="verify observations, committed output and links")
    mode.add_argument("--analysis-only", action="store_true", help="verify observations without rendering or writing")
    mode.add_argument("--refresh-upstream", type=Path, metavar="JAR", help="render and record pinned Java SVGs")
    mode.add_argument("--verify-upstream", type=Path, metavar="JAR", help="replay and compare pinned Java evidence")
    mode.add_argument("--refresh-bpmn", type=Path, nargs=2, metavar=("CHROME", "BUNDLE"),
                      help="render and record pinned bpmn-js previews")
    mode.add_argument("--verify-bpmn", type=Path, nargs=2, metavar=("CHROME", "BUNDLE"),
                      help="replay and compare pinned bpmn-js previews")
    parser.add_argument("--case", action="append", help="refresh a named case (repeatable)")
    args = parser.parse_args()
    if args.case and args.refresh_upstream is None:
        parser.error("--case requires --refresh-upstream")

    cases = {}
    for path in sorted((HERE / "cases").glob("*.json")):
        try:
            cases[path.stem] = load_case(path)
        except (ValueError, OSError, ValidationError) as error:
            raise ValueError(f"{path.name}: {error}") from error
    if not cases:
        raise ValueError("no compatibility cases found")
    for case_id in args.case or []:
        if case_id not in cases:
            parser.error(f"unknown case {case_id!r}")
    plantuml_cases = {key: case for key, case in cases.items() if case["notation"] == "plantuml"}
    bpmn_cases = [case for case in cases.values() if case["notation"] == "bpmn"]
    if args.case and any(key not in plantuml_cases for key in args.case):
        parser.error("--case requires a PlantUML case")
    selected = list(plantuml_cases.values()) if args.verify_upstream else list(cases.values())

    bpmn_manifest = None
    bpmn_assets = {}
    if args.refresh_bpmn or args.verify_bpmn:
        bpmn_manifest, bpmn_assets = bpmn_oracle.capture(
            *(path.resolve() for path in (args.refresh_bpmn or args.verify_bpmn)),
            bpmn_cases, fixture_path,
        )
        if args.verify_bpmn:
            if bpmn_manifest != read_json(OUTPUT / bpmn_oracle.MANIFEST) or any(
                data != (OUTPUT / name).read_bytes() for name, data in bpmn_assets.items()
            ):
                raise ValueError("bpmn-js replay differs from the recorded results")
            print(f"Verified {len(bpmn_cases)} bpmn-js cases.")
            return
    elif not args.analysis_only and not args.verify_upstream:
        bpmn_manifest = read_json(OUTPUT / bpmn_oracle.MANIFEST)
        if (bpmn_manifest["schema_version"] != 1 or bpmn_manifest["renderer"] != bpmn_oracle.RENDERER
                or bpmn_manifest["cases"].keys() != {case["id"] for case in bpmn_cases}
                or not all(bpmn_manifest["toolchain"].get(key) for key in ("browser", "platform"))):
            raise ValueError("missing or stale bpmn-js evidence; refresh bpmn-js previews")

    manifest_path = OUTPUT / upstream.MANIFEST
    jar = args.refresh_upstream or args.verify_upstream
    java = BASELINE.java_command(jar.resolve()) if jar is not None else None
    if args.refresh_upstream:
        manifest = {
            "schema_version": 1,
            "renderer": upstream.renderer_identity(BASELINE),
            "toolchain": upstream.toolchain(java),
            "cases": {},
        }
        if args.case and manifest_path.exists():
            previous = load_manifest(manifest_path)
            if previous["toolchain"] != manifest["toolchain"]:
                raise ValueError("the renderer environment changed; refresh the entire gallery")
            manifest = previous
    elif not args.analysis_only:
        manifest = load_manifest(manifest_path)
        if manifest["cases"].keys() != plantuml_cases.keys():
            raise ValueError("missing or surplus upstream cases; refresh the Java PlantUML previews")

    with_svg = not args.analysis_only and not args.verify_upstream
    executables = {} if args.verify_upstream else {
        notation: build(notation, with_svg) for notation in dict.fromkeys(case["notation"] for case in selected)
    }
    if with_svg:
        cargo = (ROOT / "crates/diagrs/Cargo.toml").read_text(encoding="utf-8")
        diagrs_version = re.search(r'^version = "([^"]+)"$', cargo, re.MULTILINE)[1]

    outputs = {}
    gallery = []
    for case in selected:
        try:
            is_bpmn = case["notation"] == "bpmn"
            uses_snapshots = False
            if with_svg and is_bpmn:
                entry = bpmn_manifest["cases"][case["id"]]
                if args.refresh_bpmn:
                    references = entry["results"]
                    names = (bpmn_oracle.asset_name(case, index)
                             for index in range(1, len(references) + 1))
                    assets = {name: bpmn_assets[name] for name in names if name in bpmn_assets}
                else:
                    references, assets = bpmn_oracle.recorded_assets(
                        OUTPUT, case, bpmn_oracle.facts(case, fixture_path), entry
                    )
                outputs.update(assets)
            elif not args.analysis_only:
                facts, blocks = upstream.prepare_case(case, BASELINE, fixture_path)
                case_id = case["id"]
                uses_snapshots = "url_transport" in facts
                if args.refresh_upstream and (not args.case or case_id in args.case):
                    references, assets = upstream.render_case(java, case, facts, blocks, fixture_path)
                    manifest["cases"][case_id] = {**facts, "results": references}
                else:
                    references, assets = upstream.recorded_assets(
                        OUTPUT, case, facts, manifest["cases"][case_id]
                    )
                    if args.verify_upstream:
                        replayed = upstream.render_case(java, case, facts, blocks, fixture_path)
                        if replayed != (references, assets):
                            raise ValueError("Java replay differs from the recorded results")
                        continue
                outputs.update(assets)
            observed, verified = run_case(executables[case["notation"]], case, with_svg)
            if with_svg:
                has_pair = any("svg" in preview and ref["status"] == "accepted"
                               for preview, ref in zip(observed["previews"], references, strict=True))
                gallery.append((not has_pair, case["title"], gallery_case(case, observed, references, assets, diagrs_version)))
                outputs[f"{case['id']}.md"] = markdown(
                    case, observed, verified, references, diagrs_version, uses_snapshots
                )
                for index, preview in enumerate(observed["previews"], 1):
                    if "svg" in preview:
                        outputs[image_name(case, index)] = preview["svg"]
                    if "png" in preview:
                        outputs[image_name(case, index, "png")] = bytes(preview["png"])
        except (ValueError, KeyError, TypeError, OSError, ElementTree.ParseError,
                subprocess.TimeoutExpired) as error:
            raise ValueError(f"{case['id']}: {error}") from error
    if with_svg:
        outputs[upstream.MANIFEST] = json.dumps(manifest, ensure_ascii=False, indent=2, sort_keys=True) + "\n"
        outputs[bpmn_oracle.MANIFEST] = json.dumps(bpmn_manifest, ensure_ascii=False, indent=2, sort_keys=True) + "\n"
        outputs["README.md"] = index_markdown(selected)
        options = "".join(f'<option value="{c["id"]}">{escape(c["title"])}</option>' for c in selected)
        template = Template((HERE / "gallery.html").read_text(encoding="utf-8"))
        outputs["index.html"] = template.substitute(
            case_count=len(selected), block_count=sum(len(c["previews"]) for c in selected),
            options=options, cards="\n".join(card for _, _, card in sorted(gallery)),
        )
        if args.check:
            check_outputs(outputs)
        else:
            OUTPUT.mkdir(parents=True, exist_ok=True)
            for name, value in outputs.items():
                (OUTPUT / name).write_bytes(output_bytes(value))
    print(f"Verified {len(selected)} cases" + (f" and {len(outputs)} generated files." if with_svg else "."))


def output_bytes(value):
    return value.encode() if isinstance(value, str) else value


def check_outputs(outputs):
    stale = [
        name for name, value in outputs.items()
        if not (OUTPUT / name).is_file() or (OUTPUT / name).read_bytes() != output_bytes(value)
    ]
    extra = {path.name for path in OUTPUT.iterdir()} - outputs.keys() if OUTPUT.is_dir() else set()
    if stale or extra:
        raise ValueError(f"missing or stale output: {sorted(stale)}; unexpected output: {sorted(extra)}")
    check_links(outputs)


def markdown_targets(content):
    fence_marker = None
    for line in content.splitlines():
        marker = re.match(r"^(`{3,})", line)
        if marker:
            if fence_marker is None:
                fence_marker = marker[1]
            elif line == fence_marker:
                fence_marker = None
        elif fence_marker is None:
            yield from re.findall(r"\]\(([^ )]+)\)", line)


def check_links(outputs):
    matrix_pages = sorted(DOCS.glob("*.md"))
    inbound = set()
    for page in [*matrix_pages, *(OUTPUT / name for name in outputs if name.endswith(".md"))]:
        for target in markdown_targets(page.read_text(encoding="utf-8")):
            url = urlsplit(target)
            if url.scheme or url.netloc:
                continue
            destination = (page.parent / unquote(url.path)).resolve() if url.path else page
            if not destination.exists():
                raise ValueError(f"{page.relative_to(ROOT)}: broken link to {target}")
            if url.fragment and destination.suffix == ".md":
                headings = re.findall(r"^#+ +(.+)$", destination.read_text(encoding="utf-8"), re.MULTILINE)
                anchors = {re.sub(r"[^\w -]", "", heading.lower()).replace(" ", "-") for heading in headings}
                if url.fragment not in anchors:
                    raise ValueError(f"{page.relative_to(ROOT)}: missing anchor in {target}")
            if page in matrix_pages and destination.parent == OUTPUT:
                inbound.add(destination.name)
    unlinked = {name for name in outputs if name.endswith(".md") and name != "README.md"} - inbound
    if unlinked:
        raise ValueError(f"example pages missing matrix links: {sorted(unlinked)}")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError, subprocess.SubprocessError) as error:
        sys.exit(str(error))
