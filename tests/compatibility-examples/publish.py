# /// script
# requires-python = ">=3.10"
# dependencies = ["jsonschema==4.25.1"]
# ///

"""Check public consumer observations and publish compatibility pages."""
import argparse
import importlib.util
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
from urllib.parse import quote, unquote, urlsplit
from xml.etree import ElementTree

from jsonschema import Draft202012Validator, ValidationError

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DOCS = ROOT / "docs/compatibility"
OUTPUT = DOCS / "examples"
EXAMPLE = "compatibility_observe"


def load_comparator():
    spec = importlib.util.spec_from_file_location(
        "plantuml_baseline", HERE.parent / "plantuml-baseline/check.py"
    )
    module = importlib.util.module_from_spec(spec)
    # Loading a comparison helper must leave a clean checkout clean.
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module.fact_differences


fact_differences = load_comparator()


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
    if case["version"] != 1 or case["notation"] != "plantuml":
        raise ValueError("the available runner handles version 1 PlantUML cases")
    if case["id"] != path.stem:
        raise ValueError("case ID must match its filename")
    names = set()
    for entry in [case["input"], *case.get("resources", []), *case.get("bundled_sources", [])]:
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


def build(with_svg):
    command = ["cargo", "build", "--locked", "-p", "pipeline-consumer", "--example", EXAMPLE,
               "--message-format=json"]
    if with_svg:
        command.extend(["--features", "render,sequence-render"])
    result = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE)
    executable = None
    for line in result.stdout.splitlines():
        message = json.loads(line)
        if message["reason"] == "compiler-message":
            print(message["message"]["rendered"] or message["message"]["message"],
                  file=sys.stderr, end="")
        if message["reason"] == "compiler-artifact" and message["target"]["name"] == EXAMPLE:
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
        "permissions": case.get("permissions", []),
        "with_svg": with_svg,
        "png_blocks": [index for index, preview in enumerate(case["previews"], 1) if preview.get("png")],
    }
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


def markdown(case, observed, verified):
    parts = [
        f"# {case['title']}",
        "[PlantUML support matrix](../plantuml.md) · [Example index](README.md)",
        case["description"],
        "## Input",
    ]
    grants = case.get("permissions", [])
    parts.append("Enabled input grants are " + ", ".join(f"`{grant}`" for grant in grants) + "."
                 if grants else "Uses default input permissions (all grants off).")
    for entry in [case["input"], *case.get("resources", [])]:
        contents = source_file(entry["name"], entry["file"])["text"]
        parts.extend([f"[`{entry['name']}`]({link(entry['file'])})", fence(contents, "text")])

    if bundled := case.get("bundled_sources"):
        links = ", ".join(f"[`{entry['name']}`]({link(entry['file'])})" for entry in bundled)
        parts.append(f"Bundled input files are {links}.")
    parts.append("## Diagrs output")
    for index, preview in enumerate(observed["previews"], 1):
        block = observed["blocks"][str(index)]
        partial = block["completeness"] != "Complete"
        if "svg" in preview:
            caption = "Partial preview" if partial else "Preview"
            parts += [
                f"**Block {index} · {caption}** (`{preview['engine']}` layout)",
                f"![{case['title']}, block {index}]({image_name(case, index)})",
            ]
            if "png" in preview:
                parts.append(f"[PNG export]({image_name(case, index, 'png')})")
            if "verified_svg_facts" in preview:
                parts.append("<details>\n<summary>Verified SVG observations</summary>")
                parts.append(fence(json.dumps(preview["verified_svg_facts"], ensure_ascii=False, indent=2), "json"))
                parts.append("</details>")
            if partial:
                parts.append("The SVG shows the surviving model. See diagnostics below.")
        else:
            parts.append(f"**Block {index} · No preview.** Analysis returned no family model.")
        if block["diagnostics"]:
            parts.append("\n".join(map(describe_diagnostic, block["diagnostics"])))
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
        upstream = read_json(fixture_path(case["upstream"]))
        parts += [
            "## Upstream comparison",
            f"The [recorded Java PlantUML {upstream['java_version']} syntax oracle]"
            f"({link(case['upstream'])}) checked the upstream fixture. "
            "The diagrs observations above were generated independently.",
            "\n".join(java_outcome(index, block["java"])
                      for index, block in enumerate(upstream["blocks"], 1)),
        ]
    return "\n\n".join(parts) + "\n"


def java_outcome(index, result):
    if result["status"] == "accepted":
        return f"- Block {index} accepted as `{result['type']}`."
    return f"- Block {index} rejected at oracle line {result['line']}. {result['message']}"


def index_markdown(cases):
    entries = "\n".join(f"- [{case['title']}]({case['id']}.md)" for case in cases)
    return (
        "# PlantUML compatibility examples\n\n"
        "Each example uses the public diagrs API. See the [support matrix](../plantuml.md) "
        "for the scope of each claim and the [case format and commands]"
        "(../../../tests/compatibility-examples/README.md) to reproduce the pages.\n\n"
        f"{entries}\n"
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="verify observations, committed output and links")
    mode.add_argument("--analysis-only", action="store_true", help="verify observations without rendering or writing")
    args = parser.parse_args()
    cases = []
    for path in sorted((HERE / "cases").glob("*.json")):
        try:
            cases.append(load_case(path))
        except (ValueError, OSError, ValidationError) as error:
            raise ValueError(f"{path.name}: {error}") from error
    if not cases:
        raise ValueError("no compatibility cases found")

    with_svg = not args.analysis_only
    executable = build(with_svg)
    outputs = {}
    for case in cases:
        try:
            observed, verified = run_case(executable, case, with_svg)
            if with_svg:
                outputs[f"{case['id']}.md"] = markdown(case, observed, verified)
                for index, preview in enumerate(observed["previews"], 1):
                    if "svg" in preview:
                        outputs[image_name(case, index)] = preview["svg"]
                    if "png" in preview:
                        outputs[image_name(case, index, "png")] = bytes(preview["png"])
        except (ValueError, KeyError, TypeError, OSError, ElementTree.ParseError) as error:
            raise ValueError(f"{case['id']}: {error}") from error
    if with_svg:
        outputs["README.md"] = index_markdown(cases)
        if args.check:
            check_outputs(outputs)
        else:
            OUTPUT.mkdir(parents=True, exist_ok=True)
            for name, value in outputs.items():
                (OUTPUT / name).write_bytes(output_bytes(value))
    print(f"Verified {len(cases)} cases" + (f" and {len(outputs)} generated files." if with_svg else "."))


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
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
