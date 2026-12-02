"""Generate and validate the gallery's pinned Java PlantUML evidence."""

import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import platform
import subprocess
from tempfile import TemporaryDirectory
from urllib.parse import urlsplit
from xml.etree import ElementTree

VERSION = "1.2026.2"
BUILD = "bb8550d"
MANIFEST = "upstream-previews.json"
URL_ORACLE = Path(__file__).with_name("FixtureUrlOracle.java")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def asset_name(case, index):
    return f"{case['id']}-block-{index}-upstream.svg"


def elk_asset_name(case, index):
    return f"{case['id']}-block-{index}-upstream-elk.svg"


def renderer_identity(baseline):
    return {"version": VERSION, "build": BUILD, "jar_sha256": baseline.ORACLE_SHA256}


def prepare_case(case, baseline, fixture_path):
    def identify(entry):
        return {**entry, "sha256": digest(fixture_path(entry["file"]).read_bytes())}

    source = identify(case["input"])
    blocks = baseline.diagram_blocks(fixture_path(source["file"]).read_bytes())
    if len(blocks) != len(case["previews"]):
        raise ValueError(f"{case['id']}: source and preview plan have different block counts")
    facts = {
        "source": source,
        "resources": [identify(entry) for entry in case.get("resources", [])],
        "diagrs_bundled_sources": [identify(entry) for entry in case.get("bundled_sources", [])],
        "block_sha256": [digest(block) for block in blocks],
    }
    if images := case.get("image_resources"):
        facts["image_resources"] = [identify(entry) for entry in images]
    if any(is_url(entry["name"]) for entry in facts["resources"] + facts.get("image_resources", [])):
        facts["url_transport"] = {
            "mode": "offline-exact-snapshots",
            "launcher_sha256": digest(URL_ORACLE.read_bytes()),
        }
    if "upstream" in case:
        path = case["upstream"]
        data = fixture_path(path).read_bytes()
        facts["syntax_oracle"] = {
            "file": path, "sha256": digest(data), "origin": json.loads(data)["provenance"],
        }
    return facts, blocks


def is_url(identity):
    url = urlsplit(identity)
    return url.scheme in ("http", "https") and bool(url.netloc)


def java_environment():
    return {
        "PATH": os.environ.get("PATH", os.defpath),
        "LANG": "C",
        "TZ": "UTC",
        "PLANTUML_SECURITY_PROFILE": "ALLOWLIST",
    }


def toolchain(java):
    def version(command):
        result = subprocess.run(command, env=java_environment(), capture_output=True,
                                check=True, timeout=30)
        return (result.stdout + result.stderr).decode("utf-8").strip()

    return {
        "platform": f"{platform.system()} {platform.machine()}",
        "java": version([java[0], "-version"]),
        "graphviz": version(["dot", "-V"]),
    }


def render_case(java, case, facts, blocks, fixture_path):
    results = []
    assets = {}
    with TemporaryDirectory(prefix="diagrs-upstream-") as directory:
        root = Path(directory).resolve()
        fixture = root / "fixture"
        source = facts["source"]
        urls = {}
        for entry in [source, *facts["resources"], *facts.get("image_resources", [])]:
            identity = entry["name"]
            data = fixture_path(entry["file"]).read_bytes()
            if digest(data) != entry["sha256"]:
                raise ValueError(f"fixture changed while rendering {entry['file']}")
            if entry is not source and is_url(identity):
                target = root / f"url-{len(urls)}"
                urls[identity] = target
            else:
                relative = PurePosixPath(identity)
                if relative.is_absolute() or ".." in relative.parts or urlsplit(identity).scheme:
                    raise ValueError(f"cannot stage local Java fixture identity {identity!r}")
                target = fixture / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)

        command = [
            *java[:2], "-Duser.language=en", "-Duser.country=US",
            f"-Duser.home={root}", f"-Dplantuml.allowlist.path={fixture}",
        ]
        if urls:
            # PlantUML's allowlist uses prefixes. The launcher enforces exact lookup
            # and handles both HTTP protocols without forwarding any request.
            command += [
                "-Dplantuml.allowlist.url=" + ";".join(urls),
                "--class-path", java[-1], str(URL_ORACLE), str(len(urls)),
            ]
            for identity, path in urls.items():
                command += [identity, str(path)]
        else:
            command += java[2:]
        command += ["-charset", "UTF-8"]

        def invoke(block, *args):
            return subprocess.run(
                [*command, *args],
                cwd=(fixture / source["name"]).parent,
                env=java_environment(),
                input=block,
                capture_output=True,
                timeout=45,
            )

        expected = None
        if oracle := facts.get("syntax_oracle"):
            expected = json.loads(fixture_path(oracle["file"]).read_bytes())
            if expected["java_version"] != VERSION or len(expected["blocks"]) != len(blocks):
                raise ValueError("the reviewed syntax oracle targets a different version or block count")

        for index, block in enumerate(blocks, 1):
            syntax = invoke(block, "-syntax")
            lines = syntax.stdout.decode("utf-8").splitlines()
            if syntax.returncode == 0 and lines and lines[0] != "ERROR":
                standalone_type = {("OTHER", "(Creole)"): "CREOLE", ("OTHER", "(Json)"): "JSON",
                                   ("OTHER", "(Yaml)"): "YAML"}
                diagram_type = standalone_type.get(tuple(lines[:2]), lines[0])
                verdict = {"status": "accepted", "type": diagram_type}
            elif syntax.returncode == 200 and len(lines) == 3 and lines[0] == "ERROR":
                verdict = {"status": "rejected", "line": int(lines[1]), "message": lines[2]}
            else:
                raise ValueError(f"block {index}: Java syntax exited {syntax.returncode}: "
                                 f"{syntax.stdout!r} {syntax.stderr!r}")
            if expected and verdict != expected["blocks"][index - 1]["java"]:
                raise ValueError(f"block {index}: Java syntax differs from reviewed oracle: {verdict}")

            if verdict["status"] == "rejected":
                results.append(verdict)
                continue

            image = invoke(block, "-nometadata", "-tsvg", "-pipe")
            if image.returncode != 0:
                raise ValueError(f"block {index}: Java SVG export exited {image.returncode}: "
                                 f"{(image.stderr or image.stdout)[:2000]!r}")
            validate_svg(image.stdout, verdict["type"])
            assets[asset_name(case, index)] = image.stdout
            result = {**verdict, "svg_sha256": digest(image.stdout)}
            if verdict["type"] in ("JSON", "YAML"):
                if diagnostic := data_error_card(image.stdout, verdict["type"]):
                    result["render_diagnostic"] = diagnostic
            if verdict["type"] in ("DESCRIPTION", "CLASS"):
                elk = invoke(block, "-Playout=elk", "-nometadata", "-tsvg", "-pipe")
                svg = ElementTree.fromstring(elk.stdout)
                if (svg.get("data-diagram-type") is None
                        and b"net.sourceforge.plantuml.elk." in elk.stdout):
                    result["elk"] = {"status": "crashed", "message": next(svg.itertext())}
                else:
                    if elk.returncode:
                        raise ValueError(f"block {index}: ELK export exited {elk.returncode}: {elk.stderr[:1000]!r}")
                    validate_svg(elk.stdout, verdict["type"])
                    result["elk"] = {"status": "accepted", "svg_sha256": digest(elk.stdout)}
                    assets[elk_asset_name(case, index)] = elk.stdout
            if verdict["type"] == "CREOLE":
                result["elk"] = {
                    "status": "not-applicable",
                    "message": "Standalone Creole uses Java's text layout.",
                }
            results.append(result)
    return results, assets


def data_error_card(svg, diagram_type):
    root = ElementTree.fromstring(svg)
    namespace = "{http://www.w3.org/2000/svg}"
    group = root.find(namespace + "g")
    if group is None or len(group) != 1:
        return None
    label = group[0]
    diagnostic = f"Your data does not sound like {diagram_type} data"
    if (label.tag == namespace + "text" and label.get("font-family") == "Courier"
            and " ".join((label.text or "").split()) == diagnostic):
        return diagnostic
    return None


def validate_svg(data, diagram_type):
    svg = ElementTree.fromstring(data)
    if (svg.tag != "{http://www.w3.org/2000/svg}svg"
        or svg.get("data-diagram-type") != (None if diagram_type == "CREOLE" else diagram_type)
        or not len(svg)):
        raise ValueError(f"expected a populated Java PlantUML {diagram_type} SVG")
    for element in svg.iter():
        # Keep authored hyperlinks. Disallow fetched image data in the offline preview.
        if element.tag == "{http://www.w3.org/2000/svg}image":
            href = element.get("{http://www.w3.org/1999/xlink}href", element.get("href", ""))
            if not href.startswith("data:"):
                raise ValueError("Java SVG contains a non-embedded image reference")


def recorded_assets(output, case, facts, record):
    if {key: value for key, value in record.items() if key != "results"} != facts:
        raise ValueError("stale upstream fixture provenance; refresh the Java PlantUML previews")
    results = record["results"]
    if len(results) != len(facts["block_sha256"]):
        raise ValueError("missing or surplus upstream block results")
    assets = {}
    for index, result in enumerate(results, 1):
        status = result["status"]
        if status == "accepted":
            name = asset_name(case, index)
            path = output / name
            if not path.is_file() or digest(data := path.read_bytes()) != result["svg_sha256"]:
                raise ValueError(f"block {index}: missing or stale upstream SVG {name}")
            validate_svg(data, result["type"])
            assets[name] = data
            if result["type"] in ("JSON", "YAML"):
                expected = data_error_card(data, result["type"])
                if result.get("render_diagnostic") != expected:
                    raise ValueError(f"block {index}: stale Java {result['type']} error-card verdict")
            if result["type"] in ("DESCRIPTION", "CLASS"):
                elk = result["elk"]
                if elk["status"] == "accepted":
                    name = elk_asset_name(case, index)
                    if not (output / name).is_file() or digest(data := (output / name).read_bytes()) != elk["svg_sha256"]:
                        raise ValueError(f"block {index}: missing or stale upstream ELK SVG {name}")
                    validate_svg(data, result["type"])
                    assets[name] = data
                elif elk["status"] != "crashed" or not elk.get("message"):
                    raise ValueError(f"block {index}: invalid ELK result")
            elif result["type"] == "CREOLE":
                if result.get("elk", {}).get("status") != "not-applicable" or not result["elk"].get("message"):
                    raise ValueError(f"block {index}: missing standalone Creole layout scope")
        elif status == "rejected":
            if not isinstance(result["line"], int) or not result["message"]:
                raise ValueError(f"block {index}: invalid upstream rejection")
        else:
            raise ValueError(f"block {index}: invalid upstream result")
    return results, assets
