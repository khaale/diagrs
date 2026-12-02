# /// script
# requires-python = ">=3.10"
# dependencies = ["jsonschema==4.25.1"]
# ///

"""Check PlantUML acceptance and compare independent semantic observations."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

from jsonschema import Draft202012Validator, ValidationError


ROOT = Path(__file__).resolve().parent
ORACLE_SHA256 = "7a3eacbccd08311f14b107b1254e179adc1f81fa8bd52bbaf563a37f00ea026f"


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def java_command(jar):
    digest = hashlib.sha256(jar.read_bytes()).hexdigest()
    if digest != ORACLE_SHA256:
        raise ValueError(f"{jar}: expected PlantUML 1.2026.2 SHA-256 {ORACLE_SHA256}, got {digest}")
    return ["java", "-Djava.awt.headless=true", "-jar", str(jar)]


def diagram_blocks(source):
    """Split authored frames, including optional names and a comment preamble."""
    blocks = []
    current = None
    closing = None
    in_comment = False
    for number, line in enumerate(source.splitlines(keepends=True), 1):
        content = line.strip()
        literal = current is not None and closing in (b"@endfiles", b"@endjson", b"@endyaml")
        comment = not literal and (in_comment or content.startswith((b"/'", b"'")))
        if not literal and (in_comment or content.startswith(b"/'")):
            in_comment = b"'/" not in (content if in_comment else content[2:])
        marker = content.split(None, 1)[0] if content and not comment else b""
        if marker in (b"@startuml", b"@startcreole", b"@startfiles", b"@startjson", b"@startyaml"):
            if current is not None:
                raise ValueError(f"line {number}: nested {marker.decode()}")
            current = []
            closing = b"@end" + marker[len(b"@start"):]
        if current is not None:
            current.append(line)
            if marker == closing:
                blocks.append(b"".join(current))
                current = None
        elif content and not comment:
            raise ValueError(f"line {number}: text outside a diagram block")
    if current is not None or not blocks:
        raise ValueError("expected at least one complete diagram block")
    return [source] if len(blocks) == 1 else blocks


def check_oracle(java, case, expected_blocks):
    source = case / "input.puml"
    try:
        blocks = diagram_blocks(source.read_bytes())
    except ValueError as error:
        raise ValueError(f"{source}: {error}") from error
    if len(blocks) != len(expected_blocks):
        raise ValueError(f"{case.name}: expected {len(expected_blocks)} blocks, found {len(blocks)}")

    passed = True
    for index, (block, expected) in enumerate(zip(blocks, expected_blocks), 1):
        result = subprocess.run(
            [*java, "-charset", "UTF-8", "-syntax"],
            cwd=source.parent,
            input=block,
            capture_output=True,
            timeout=30,
        )
        lines = result.stdout.decode("utf-8").splitlines()
        verdict = expected["java"]
        if verdict["status"] == "accepted":
            matches = result.returncode == 0 and lines[:1] == [verdict["type"]]
        else:
            matches = result.returncode == 200 and lines == [
                "ERROR", str(verdict["line"]), verdict["message"],
            ]
        location = f"{case.name} block {index}"
        if matches:
            print(f"{location}: Java {verdict['status']} (exit {result.returncode})")
        else:
            print(
                f"{location}: expected Java {verdict}, got exit {result.returncode}, "
                f"stdout {lines!r}, stderr {result.stderr.decode('utf-8', errors='replace')!r}",
                file=sys.stderr,
            )
            passed = False
    return passed


def fact_differences(expected, observed, path):
    if type(expected) is not type(observed):
        yield f"{path}: expected {expected!r}, got {observed!r}"
    elif isinstance(expected, dict):
        for key, value in expected.items():
            field = f"{path} / {key}"
            if key not in observed:
                yield f"{field}: missing (expected {value!r})"
            else:
                yield from fact_differences(value, observed[key], field)
    elif isinstance(expected, list):
        if len(expected) != len(observed):
            yield f"{path}: expected {len(expected)} items, got {len(observed)}"
        else:
            for index, (value, actual) in enumerate(zip(expected, observed)):
                yield from fact_differences(value, actual, f"{path} / [{index}]")
    elif expected != observed:
        yield f"{path}: expected {expected!r}, got {observed!r}"


def compare(case, expected_blocks, observation):
    blocks = observation.get("blocks") if isinstance(observation, dict) else None
    if not isinstance(blocks, dict):
        raise ValueError("observed JSON must contain a 'blocks' object")

    expected = {str(index): block for index, block in enumerate(expected_blocks, 1)}
    for index in blocks.keys() - expected.keys():
        raise ValueError(f"{case.name} block {index}: unexpected observed block")
    differences = []
    matched = 0
    for index, block in expected.items():
        path = f"{case.name} block {index}"
        if index not in blocks:
            differences.append(f"{path}: missing observed block")
            continue
        block_differences = list(fact_differences(block["facts"], blocks[index], path))
        if block_differences:
            differences.extend(block_differences)
            continue
        if block["java"]["status"] == "rejected":
            print(f"{path}: invalid source according to Java")
            continue
        matched += 1
        print(f"{path}: reviewed semantic facts match")
    if differences:
        for difference in differences:
            print(difference, file=sys.stderr)
        if matched:
            print(f"{case.name}: partial semantic coverage")
        return False
    if matched:
        print(f"{case.name}: semantic facts match")
    return True


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jar", required=True, type=Path)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("version", help="verify the pinned artifact and print its version")
    oracle = commands.add_parser("oracle", help="validate expectations and check Java acceptance")
    oracle.add_argument("case", nargs="?")
    comparison = commands.add_parser("compare", help="check Java acceptance and compare semantic facts")
    comparison.add_argument("case")
    comparison.add_argument("observed", type=Path)
    args = parser.parse_args()

    try:
        java = java_command(args.jar.resolve())
        if args.command == "version":
            return subprocess.run([*java, "-version"], timeout=30).returncode

        schema = read_json(ROOT / "expectation.schema.json")
        Draft202012Validator.check_schema(schema)
        validator = Draft202012Validator(schema)
        cases = {path.name: path for path in sorted((ROOT / "cases").iterdir()) if path.is_dir()}
        if args.case and args.case not in cases:
            raise ValueError(f"unknown case {args.case!r}")
        selected = [cases[args.case]] if args.case else list(cases.values())
        if not selected:
            raise ValueError("no baseline cases found")

        passed = True
        for case in selected:
            path = case / "expected.json"
            expected = read_json(path)
            try:
                validator.validate(expected)
            except ValidationError as error:
                raise ValueError(f"{path}: {error.json_path}: {error.message}") from error
            blocks = expected["blocks"]
            passed = check_oracle(java, case, blocks) and passed

        if args.command == "compare" and passed:
            sys.stdout.flush()
            passed = compare(selected[0], blocks, read_json(args.observed))
        return 0 if passed else 1
    except (OSError, ValueError, subprocess.TimeoutExpired) as error:
        print(error, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
