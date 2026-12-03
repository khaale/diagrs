#!/usr/bin/env python3
"""Compare the pinned Java process and a release-built plantuml on PATH."""

import argparse
from dataclasses import dataclass, field
import hashlib
from io import BytesIO
import os
import select
from pathlib import Path
import shlex
import stat
import shutil
import subprocess
from tempfile import TemporaryDirectory
from xml.etree import ElementTree

from PIL import Image


BASELINE = Path(__file__).resolve().parents[1] / "plantuml-baseline" / "cases"
SELECTION = BASELINE.parents[1] / "pipeline-consumer" / "fixtures" / "include-selection"
JAR_SHA256 = "7a3eacbccd08311f14b107b1254e179adc1f81fa8bd52bbaf563a37f00ea026f"
CALLER = 'exec plantuml "$@"'
SEQUENCE = ("Client", "Billing", "pay")
SYNTAX = b"SEQUENCE\n(2 participants)\n"
ERROR_TEXT = ("this is deliberately invalid plantuml !?!", "Syntax Error?")
INVALID = b"ERROR\n2\nSyntax Error? (Assumed diagram type: sequence)\n"
SUMMARY = b"Some diagram description contains errors\n"
NO_FILE = b"No file found\n"
NO_DIAGRAM = b"No diagram found\n"
FILE_ERROR = b"Error line 3 in file: src/bad.puml\n"


def fixture(case):
    return (BASELINE / case / "input.puml").read_bytes()


GOOD = fixture("sequence-message")
BAD = fixture("invalid-sequence")
STRUCTURE = fixture("nested-packages")
MULTI = fixture("multi-block")
LOCAL = fixture("local-include")
ACTIVITY = fixture("activity-style")
FOREIGN_BLOCK = b"@startgantt\n[Task] lasts 1 day\n@endgantt\n"
DATA = BASELINE.parents[1] / "plantuml-files-json"
FILES_BLOCK = (DATA / "interleaved.puml").read_bytes()
JSON_BLOCK = (DATA / "nested.puml").read_bytes()
DATA_RECOVERY = (DATA / "recovery.puml").read_bytes()
YAML_FIXTURES = DATA.with_name("plantuml-yaml")
YAML_BLOCK = (YAML_FIXTURES / "nested.puml").read_bytes()
YAML_MIXED = (YAML_FIXTURES / "mixed.puml").read_bytes()
YAML_RECOVERY = (YAML_FIXTURES / "recovery.puml").read_bytes()
YAML_COMPAT = tuple(
    (name, (YAML_FIXTURES / f"{name}.puml").read_bytes(), labels)
    for name, labels in (
        ("percent", (("reading", "%", "% ready"),)),
        ("bracket-key", (("[west] region", "[v2] task", "ready", "[v3] queued, north",
                         "[v4] ready", "[north]region [v5]", "present"),)),
        ("legacy-terminator", (("Juniper",), ("Rook", "Finch", "ping"))),
        ("strict-flow", (("list", "map", "west", "east", "[a]", "check"),)),
        ("literal-close", (("content",),)),
    )
)
EMPTY_COMMENT = b"@startuml\n/' hello '/\n@enduml\n"


@dataclass(frozen=True)
class Case:
    name: str
    args: tuple[str, ...]
    status: int = 0
    stdin: bytes = b""
    inputs: dict[str, bytes] = field(default_factory=dict)
    outputs: dict[str, tuple[str, ...]] = field(default_factory=dict)
    stdout: bytes | tuple = b""
    stderr: bytes = b""
    rust_only: bool = False
    stderr_contains: tuple[bytes, ...] = ()
    empty_dirs: tuple[str, ...] = ()
    links: dict[str, str] = field(default_factory=dict)
    hardlinks: dict[str, str] = field(default_factory=dict)
    retained_modes: dict[str, int] = field(default_factory=dict)
    absent_labels: tuple[str, ...] = ()


def tree(root):
    return {
        item.relative_to(root).as_posix(): item.read_bytes() if item.is_file() else None
        for item in root.rglob("*")
    }


def invoke(prefix, root, arguments, stdin, caller=CALLER):
    # The executable under test is the only program on PATH. The Java
    # launcher uses an absolute JVM path, which the candidate never receives.
    env = {"PATH": str(prefix)}
    return subprocess.run(
        ["/bin/sh", "-c", caller, "caller", *arguments],
        cwd=root,
        env=env,
        input=stdin,
        capture_output=True,
        timeout=30,
        umask=0o022,
    )


def png_frames(data):
    frames = []
    position = 0
    while position < len(data):
        start = position
        assert data[position:position + 8] == b"\x89PNG\r\n\x1a\n", "expected PNG frame signature"
        position += 8
        while position + 12 <= len(data):
            size = int.from_bytes(data[position:position + 4], "big")
            kind = data[position + 4:position + 8]
            position += size + 12
            if kind == b"IEND":
                assert size == 0 and position <= len(data), "invalid PNG end chunk"
                payload = data[start:position]
                with Image.open(BytesIO(payload)) as image:
                    assert image.format == "PNG"
                    image.verify()
                with Image.open(BytesIO(payload)) as image:
                    image.load()
                    assert image.width > 1 and image.height > 1
                    rgba = image.convert("RGBA")
                    assert len(rgba.getcolors(rgba.width * rgba.height)) > 1, "blank PNG"
                    frames.append((rgba.size, rgba.tobytes()))
                break
        else:
            raise AssertionError("PNG frame is missing its end chunk")
    return frames


def svg_frames(data, expected, absent=()):
    for tokens in expected:
        first, end, data = data.partition(b"</svg>")
        assert end, "missing SVG frame"
        root = ElementTree.fromstring(first + end)
        assert root.tag == "{http://www.w3.org/2000/svg}svg"
        elements = list(root.iter())
        namespace = "{http://www.w3.org/2000/svg}"
        assert any(element.tag in (namespace + "path", namespace + "line", namespace + "rect")
                   for element in elements), "SVG has no drawn content"
        text = list(root.itertext())
        for token in tokens:
            assert any(token in node for node in text), (token, text)
        for token in absent:
            assert all(token not in node for node in text), (token, text)
    assert not data.strip(), "unexpected bytes after SVG frames"


def assert_case(case, prefix, root):
    root.mkdir()
    for name, data in case.inputs.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    for path, target in case.links.items():
        (root / path).symlink_to(target)
    for path, target in case.hardlinks.items():
        (root / path).hardlink_to(root / target)
    for path, mode in case.retained_modes.items():
        (root / path).chmod(mode)
    before = tree(root)
    result = invoke(prefix, root, [str(root / arg[5:]) if arg.startswith("@abs:") else arg
                                  for arg in case.args], case.stdin)
    after = tree(root)
    changed_files = {name: data for name, data in after.items()
                     if data is not None and data != before.get(name)}
    new_dirs = {name for name, data in after.items() if name not in before and data is None}
    wanted_dirs = {parent.as_posix() for name in case.outputs
                   for parent in Path(name).parents if parent != Path(".") and parent.as_posix() not in before}
    wanted_dirs.update(case.empty_dirs)
    log = (result.returncode, result.stdout[:200], result.stderr, sorted(changed_files), sorted(new_dirs))
    assert result.returncode == case.status, log
    assert all(after.get(name) == data for name, data in before.items()
               if name not in case.outputs), "input changed"
    assert set(changed_files) == set(case.outputs) and new_dirs == wanted_dirs, log
    for path, mode in case.retained_modes.items():
        assert stat.S_IMODE((root / path).stat().st_mode) == mode, path
    for name, tokens in case.outputs.items():
        if name.endswith(".png"):
            assert len(png_frames(changed_files[name])) == 1, name
        else:
            svg_frames(changed_files[name], (tokens,), case.absent_labels)
    if isinstance(case.stdout, bytes):
        assert result.stdout == case.stdout, log
    elif case.stdout[0] == "png":
        assert len(png_frames(result.stdout)) == case.stdout[1], log
    else:
        svg_frames(result.stdout, case.stdout[1:], case.absent_labels)
    if case.stderr_contains:
        for token in case.stderr_contains:
            assert token in result.stderr, log
    else:
        assert result.stderr == case.stderr, log


def oracle_cases():
    data_inputs = {"files.puml": FILES_BLOCK, "data.puml": JSON_BLOCK}
    data_labels = (("same.txt", "overview.txt"), ("clé", "count", "9007199254740993"))
    data = [
        Case("data-file-svg", ("-tsvg", *data_inputs), inputs=data_inputs,
             outputs=dict(zip(("files.svg", "data.svg"), data_labels))),
        Case("data-file-png", ("-tpng", *data_inputs), inputs=data_inputs,
             outputs={"files.png": (), "data.png": ()}),
        Case("data-pipe-svg", ("-tsvg", "-pipe"), stdin=FILES_BLOCK + JSON_BLOCK,
             stdout=("svg", *data_labels)),
        Case("data-pipe-png", ("-tpng", "-pipe"), stdin=FILES_BLOCK + JSON_BLOCK,
             stdout=("png", 2)),
        Case("yaml-mixed-pipe-svg", ("-tsvg", "-pipe"), stdin=YAML_MIXED,
             stdout=("svg", ("first frame",), ("second", "beta", "alpha"), ("third",))),
        Case("yaml-mixed-pipe-png", ("-tpng", "-pipe"), stdin=YAML_MIXED,
             stdout=("png", 3)),
        Case("yaml-syntax", ("-syntax",), stdin=YAML_BLOCK,
             stdout=b"OTHER\n(Yaml)\n"),
        Case("data-syntax", ("-syntax",), stdin=FILES_BLOCK + JSON_BLOCK,
             stdout=b"FILES\n(Files)\nOTHER\n(Json)\n"),
    ]
    for name, text, labels in YAML_COMPAT:
        data.extend((
            Case(f"yaml-{name}-svg", ("-tsvg", "-pipe"), stdin=text, stdout=("svg", *labels)),
            Case(f"yaml-{name}-png", ("-tpng", "-pipe"), stdin=text, stdout=("png", len(labels))),
        ))
    data.append(Case(
        "yaml-legacy-terminator-with-trivia", ("-tsvg", "-pipe"),
        stdin=(YAML_FIXTURES / "legacy-terminator.puml").read_bytes()
              .replace(b"@endyaml", b"\n' trailing comment\n@endyaml"),
        stdout=("svg", ("Juniper",), ("Rook", "Finch", "ping")),
    ))
    src = {"src/flow file.puml": GOOD}
    return data + [
        Case("default-file-png", ("src/flow file.puml",), inputs=src, outputs={"src/flow file.png": ()}),
        Case("legacy-png", ("-tpng", "src/flow file.puml"), inputs=src, outputs={"src/flow file.png": ()}),
        Case("modern-png", ("--png", "src/flow file.puml"), inputs=src, outputs={"src/flow file.png": ()}),
        Case("format-png", ("--format", "png", "src/flow file.puml"), inputs=src, outputs={"src/flow file.png": ()}),
        Case("plain-legacy-png", ("-png", "src/flow file.puml"), inputs=src, outputs={"src/flow file.png": ()}),
        Case("plain-legacy-svg", ("-svg", "src/flow file.puml"), inputs=src, outputs={"src/flow file.svg": SEQUENCE}),
        Case("last-format-wins", ("--svg", "--png", "src/flow file.puml"), inputs=src, outputs={"src/flow file.png": ()}),
        Case("legacy-relative-output-and-unnamed-blocks", ("-tsvg", "-o", "out", "src/flow.puml"),
             inputs={"src/flow.puml": GOOD + GOOD.replace(b": pay", b": return")},
             outputs={"src/out/flow.svg": SEQUENCE, "src/out/flow_001.svg": ("return",)}),
        Case("odir-alias", ("-tsvg", "-odir", "out", "src/flow file.puml"), inputs=src,
             outputs={"src/out/flow file.svg": SEQUENCE}),
        Case("output-alias", ("-tsvg", "-output", "out", "src/flow file.puml"), inputs=src,
             outputs={"src/out/flow file.svg": SEQUENCE}),
        Case("modern-absolute-output-and-spaces", ("--format", "svg", "--output-dir", "@abs:out", "src/flow file.puml"),
             inputs=src, outputs={"out/flow file.svg": SEQUENCE}),
        Case("short-format-and-utf8", ("-f", "svg", "-charset", "UTF-8", "units.puml"),
             inputs={"units.puml": STRUCTURE}, outputs={"units.svg": ("Сервис заказов", "Очередь", "передаёт заказ")}),
        Case("modern-charset", ("--svg", "--charset", "UTF-8", "src/flow file.puml"),
             inputs=src, outputs={"src/flow file.svg": SEQUENCE}),
        Case("utf8-bom-file", ("--svg", "bom.puml"),
             inputs={"bom.puml": b"\xef\xbb\xbf" + GOOD}, outputs={"bom.svg": SEQUENCE}),
        Case("utf8-bom-stdin", ("-syntax",), stdin=b"\xef\xbb\xbf" + GOOD, stdout=SYNTAX),
        Case("named-blocks", ("--svg", "flow.puml"),
             inputs={"flow.puml": GOOD + GOOD.replace(b"@startuml", b'@startuml "sub/with spaces.png"') + GOOD},
             outputs={"flow.svg": SEQUENCE, "sub/with spaces.svg": SEQUENCE, "flow_001.svg": SEQUENCE}),
        Case("dotted-source-name", ("--svg", "chart.v1.puml"),
             inputs={"chart.v1.puml": GOOD}, outputs={"chart.v1.svg": SEQUENCE}),
        Case("dotted-authored-name", ("--svg", "flow.puml"),
             inputs={"flow.puml": GOOD.replace(b"@startuml", b"@startuml diagrams.v1/abc.xyz.png")},
             outputs={"diagrams.v1/abc.svg": SEQUENCE}),
        Case("relative-dot-authored-name", ("--svg", "flow.puml"),
             inputs={"flow.puml": GOOD.replace(b"@startuml", b"@startuml ./named")},
             outputs={"named.svg": SEQUENCE}),
        Case("ignore-named-blocks", ("--svg", "--ignore-startuml-filename", "flow.puml"),
             inputs={"flow.puml": GOOD.replace(b"@startuml", b"@startuml named")},
             outputs={"flow.svg": SEQUENCE}),
        Case("directory-discovery", ("--svg", "src"),
             inputs={**src, "src/extra.txt": GOOD, "src/skipped.iuml": GOOD, "src/nested/other.puml": GOOD},
             outputs={"src/flow file.svg": SEQUENCE, "src/extra.svg": SEQUENCE}),
        Case("quoted-recursive-glob", ("-tsvg", "src/**/*.puml"),
             inputs={**src, "src/deep/nested/other.puml": MULTI, "src/other.txt": GOOD},
             outputs={"src/flow file.svg": SEQUENCE, "src/deep/nested/other.svg": ("one",),
                      "src/deep/nested/other_001.svg": ("two",), "src/deep/nested/other_002.svg": ("three",)}),
        Case("question-wildcard", ("--svg", "src/flow file.pum?"), inputs=src, outputs={"src/flow file.svg": SEQUENCE}),
        Case("legacy-pipe-png", ("-pipe",), stdin=GOOD, stdout=("png", 1)),
        Case("short-pipe-png", ("-p",), stdin=GOOD, stdout=("png", 1)),
        Case("modern-pipe-svg", ("--svg", "--pipe"), stdin=GOOD, stdout=("svg", SEQUENCE)),
        Case("multi-pipe-png", ("-pipe",), stdin=GOOD + GOOD, stdout=("png", 2)),
        Case("multi-pipe-svg", ("--svg", "--pipe"), stdin=MULTI, stdout=("svg", ("one",), ("two",), ("three",))),
        Case("pipe-takes-precedence-over-file-check", ("--check-syntax", "-pipe"), stdin=GOOD, stdout=("png", 1)),
        Case("broken-pipe-png", ("-pipe",), 200, BAD, stdout=("png", 1), stderr=INVALID),
        Case("mixed-pipe-svg", ("--svg", "--pipe"), 200, GOOD + BAD + GOOD,
             stdout=("svg", SEQUENCE, ERROR_TEXT, SEQUENCE), stderr=INVALID),
        Case("pipe-with-operand-and-no-stdin", ("-pipe", "src/flow file.puml"), 50, inputs=src),
        Case("empty-stdin-syntax", ("-syntax",), 50, b" \n"),
        Case("comment-only-block-syntax", ("-syntax",), stdin=EMPTY_COMMENT, stdout=b"OTHER\n(Empty)\n"),
        Case("stdin-without-delimiters", ("-syntax",), stdin=b"Client -> Billing : pay\n", stdout=SYNTAX),
        Case("plain-stdin-syntax", ("-syntax",), 200, b"plain\n", stdout=b"ERROR\n1\nSyntax Error?\n"),
        Case("sequence-syntax", ("-syntax",), stdin=GOOD, stdout=SYNTAX),
        Case("structural-syntax", ("-syntax",), stdin=STRUCTURE, stdout=b"DESCRIPTION\n(2 entities)\n"),
        Case("class-syntax", ("-syntax",), stdin=fixture("m7p-class"), stdout=b"CLASS\n(3 entities)\n"),
        Case("object-syntax", ("-syntax",), stdin=fixture("m7p-object"), stdout=b"CLASS\n(2 entities)\n"),
        Case("use-case-syntax", ("-syntax",), stdin=fixture("m7p-use-case"), stdout=b"DESCRIPTION\n(4 entities)\n"),
        Case("deployment-syntax", ("-syntax",), stdin=fixture("m7p-deployment"), stdout=b"DESCRIPTION\n(2 entities)\n"),
        Case("stdin-syntax-error", ("-syntax",), 200, BAD, stdout=INVALID),
        Case("syntax-takes-precedence-over-pipe", ("-syntax", "-pipe"), 200, GOOD + BAD, stdout=SYNTAX + INVALID),
        Case("legacy-file-check", ("-checkonly", "src/flow file.puml"), inputs=src),
        Case("file-check-alias", ("--syntax-check", "src/flow file.puml"), inputs=src),
        Case("modern-file-check-error", ("--check-syntax", "src/bad.puml"), 200,
             inputs={"src/bad.puml": BAD}, stderr=SUMMARY),
        Case("legacy-file-check-error", ("-checkonly", "src/bad.puml"), 200,
             inputs={"src/bad.puml": BAD}, stderr=SUMMARY),
        Case("svg-error-image-and-mixed-batch", ("-tsvg", "src/flow file.puml", "src/bad.puml"),
             200, inputs={**src, "src/bad.puml": BAD},
             outputs={"src/bad.svg": ERROR_TEXT, "src/flow file.svg": SEQUENCE}, stderr=FILE_ERROR + SUMMARY),
        Case("error-between-valid-blocks", ("-tsvg", "src/bad.puml"), 200,
             inputs={"src/bad.puml": GOOD + b"\n" + BAD + GOOD},
             outputs={"src/bad.svg": SEQUENCE, "src/bad_001.svg": ERROR_TEXT, "src/bad_002.svg": SEQUENCE},
             stderr=b"Error line 7 in file: src/bad.puml\n" + SUMMARY),
        Case("suppress-file-error-image", ("--svg", "--no-error-image", "src/bad.puml"), 200,
             inputs={"src/bad.puml": BAD}, stderr=FILE_ERROR + SUMMARY),
        Case("suppress-error-preserves-block-number", ("-tsvg", "-noerror", "src/bad.puml"), 200,
             inputs={"src/bad.puml": GOOD + BAD + GOOD},
             outputs={"src/bad.svg": SEQUENCE, "src/bad_002.svg": SEQUENCE},
             stderr=b"Error line 6 in file: src/bad.puml\n" + SUMMARY),
        Case("creates-output-dir-for-check", ("--check-syntax", "-o", "out", "src/flow file.puml"),
             inputs=src, empty_dirs=("src/out",)),
        Case("creates-output-dir-with-suppressed-artifacts", ("--no-error-image", "-o", "out", "src/bad.puml"),
             200, inputs={"src/bad.puml": BAD}, stderr=FILE_ERROR + SUMMARY, empty_dirs=("src/out",)),
        Case("creates-output-dir-for-diagram-free-file", ("-tsvg", "-o", "out", "empty.puml"), 100,
             inputs={"empty.puml": b"plain\n"}, stderr=b"Warning: no image in empty.puml\n" + NO_DIAGRAM,
             empty_dirs=("out",)),
        Case("preserve-existing-output-mode", ("--svg", "flow.puml", "remote.puml"),
             inputs={"flow.puml": GOOD, "flow.svg": b"previous", "remote.puml": GOOD,
                     "remote.svg": b"previous"},
             outputs={"flow.svg": SEQUENCE, "remote.svg": SEQUENCE},
             retained_modes={"flow.svg": 0o600, "remote.svg": 0o664}),
        Case("missing-file", ("missing.puml",), 50, stderr=NO_FILE),
        Case("missing-glob", ("src/**/*.puml",), 50, stderr=NO_FILE),
        Case("missing-format-operand", ("--format",), 50, stderr=NO_FILE),
        Case("missing-output-operand", ("-o",), 50, stderr=NO_FILE),
        Case("missing-charset-operand", ("-charset",), 50, stderr=NO_FILE),
        Case("missing-operand-mixed-with-real-file", ("-tsvg", "missing.puml", "src/flow file.puml"),
             inputs=src, outputs={"src/flow file.svg": SEQUENCE}),
        Case("diagram-free-file", ("empty.puml",), 100, inputs={"empty.puml": b"plain\n"},
             stderr=b"Warning: no image in empty.puml\n" + NO_DIAGRAM),
        Case("diagram-free-check", ("--check-syntax", "empty.puml"), 100, inputs={"empty.puml": b"plain\n"},
             stderr=NO_DIAGRAM),
        Case("diagram-free-mixed-with-real-file", ("-tsvg", "empty.puml", "src/flow file.puml"),
             inputs={**src, "empty.puml": b"plain\n"}, outputs={"src/flow file.svg": SEQUENCE},
             stderr=b"Warning: no image in empty.puml\n"),
    ]


def policy_cases():
    local = b"@startuml\n!include parts/model.iuml\ncomponent Local\n@enduml\n"
    command = lambda body: b"@startuml\ncomponent Existing\n" + body + b"\n@enduml\n"
    included = {"parts/model.iuml": b"!include nested.iuml\n", "parts/nested.iuml": b"component Included\n"}
    remote = {**included, "parts/nested.iuml": b"!include https://invalid.example/input.iuml\n"}
    macros = {"defs.iuml": (BASELINE / "local-include" / "defs.iuml").read_bytes()}
    scalar = command(b'!$length = %strlen("navy")\ncomponent "Length $length"')
    conditional = command(b"!if (1 == 1)\ncomponent Selected\n!else\ncomponent Skipped\n!endif")
    loop = command(b'!$index = 0\n!while $index < 2\ncomponent "Generated $index"\n!$index = $index + 1\n!endwhile')
    loop_guard = command(b"!while (1 == 0)\ncomponent Skipped\n!endwhile")
    unsupported_builtin = command(b'component "%version()" as Version')
    expressions = "functions_and_expressions"
    local_grant = ("local_files",)
    framed = {"blocks.puml": (SELECTION / "blocks.puml").read_bytes()}
    subparts = {name: (SELECTION / name).read_bytes() for name in ("defs/parts.iuml", "defs/leaf.iuml")}
    for kind in ("file", "pipe", "syntax", "check"):
        render = kind in ("file", "pipe")
        stdin = kind in ("pipe", "syntax")

        def case(name, text, grants=(), resources=None, error=(), tokens=(), summary=b"", status=200,
                 absent=()):
            flags = tuple(arg for grant in grants for arg in ("--diagrs-allow", grant))
            mode = {"file": ("input.puml",), "check": ("--check-syntax", "input.puml"),
                    "pipe": ("--pipe",), "syntax": ("-syntax",)}[kind]
            inputs = dict(resources or {})
            if not stdin:
                inputs["input.puml"] = text
            return Case(f"{kind}-{name}", ("--svg", *flags, *mode), status if error else 0,
                        text if stdin else b"", inputs,
                        {"input.svg": tokens} if kind == "file" and not error and render else {},
                        ("svg", tokens) if kind == "pipe" and not error else summary if kind == "syntax" and not error else b"",
                        rust_only=True, stderr_contains=error, absent_labels=absent)

        yield case("local-denied", local, resources=included,
                   error=(b"local_files", b"<stdin>:2" if stdin else b"input.puml:2"))
        yield case("local-enabled-transitive", local, ("local_files",), included,
                   tokens=("Included", "Local"), summary=b"DESCRIPTION\n(2 entities)\n")
        for label, directive in (
            ("named", b"!include blocks.puml!detail"),
            ("indexed", b"!include blocks.puml!1"),
            ("missing-name", b"!include_once blocks.puml!absent"),
            ("missing-index", b"!include_many blocks.puml!9"),
        ):
            yield case(f"include-selector-{label}", command(directive), local_grant, framed,
                       tokens=("Existing", "Не выбран"), absent=("Сервис",),
                       summary=b"DESCRIPTION\n(2 entities)\n")
        yield case("include-selector-denied", command(b"!include blocks.puml!1"), resources=framed,
                   error=(b"permission denied: local_files",))
        yield case("include-selector-expression-denied", command(b"!include blocks.puml!$selector"),
                   local_grant, framed, error=(b"permission denied: functions_and_expressions",))
        yield case("include-selector-missing-file", command(b"!include missing.puml!1"), local_grant,
                   error=(b"Could not resolve resource 'missing.puml'",))
        yield case("include-selector-empty-first", b"@startuml\n!include empty.puml!1\n@enduml\n",
                   local_grant, {"empty.puml": b"@startuml\n@enduml\n@startuml\ncomponent Other\n@enduml\n"},
                   tokens=("(Empty)",), absent=("Other",), summary=b"OTHER\n(Empty)\n")
        yield case("include-subpart-selected", (SELECTION / "subpart.puml").read_bytes(), local_grant, subparts,
                   tokens=("Клиент", "Хранилище", "чтение"), absent=("Unrelated",),
                   summary=b"DESCRIPTION\n(2 entities)\n")
        yield case("include-subpart-missing", command(b"!includesub defs/parts.iuml!absent"), local_grant,
                   subparts, error=(b"Could not select include body",))
        yield case("nested-url-denied", local, ("local_files",), remote,
                   error=(b"permission denied: urls\n", b"parts/nested.iuml:1"))
        yield case("nested-url-resolver-refused", local, ("local_files", "urls"), remote,
                   error=(b"permission denied: urls (destination refused by resolver)", b"parts/nested.iuml:1"))
        yield case("procedure-denied", LOCAL, ("local_files",), macros, error=(b"macros_and_procedures",))
        yield case("procedure-enabled", LOCAL, ("local_files", "macros_and_procedures"), macros,
                   tokens=("Биллинг", "Шлюз", "запрос"), summary=b"DESCRIPTION\n(2 entities)\n")
        yield case("bundled-denied", fixture("c4-container"), error=(b"bundled_libraries",))
        yield case("bundled-enabled", fixture("c4-container"),
                   ("bundled_libraries", "macros_and_procedures", "functions_and_expressions", "conditionals", "loops"),
                   tokens=("User", "API", "calls"), summary=b"DESCRIPTION\n(2 entities)\n")
        site = b"<stdin>:3" if stdin else b"input.puml:3"
        yield case("expressions-denied", scalar,
                   error=(b"permission denied: functions_and_expressions", site))
        yield case("expressions-enabled", scalar, (expressions,),
                   tokens=("Existing", "Length 4"), summary=b"DESCRIPTION\n(2 entities)\n")
        yield case("unsupported-tim-builtin", unsupported_builtin, (expressions,),
                   error=(b"Unsupported TIM statement or expression", site))
        for feature, guard in (("conditionals", conditional), ("loops", loop_guard)):
            yield case(feature + "-denied", guard, (expressions,),
                       error=(f"permission denied: {feature}".encode(), site))
            yield case(feature + "-requires-expressions", guard, (feature,),
                       error=(b"permission denied: functions_and_expressions", site))
        yield case("conditionals-enabled", conditional, ("conditionals", expressions),
                   tokens=("Existing", "Selected"), summary=b"DESCRIPTION\n(2 entities)\n")
        yield case("loops-enabled", loop, ("loops", expressions),
                   tokens=("Existing", "Generated 0", "Generated 1"), summary=b"DESCRIPTION\n(3 entities)\n")


def rust_cases():
    yield from policy_cases()
    yield Case("unsupported-option", ("--bogus", "flow.puml"), 1,
               inputs={"flow.puml": GOOD}, rust_only=True, stderr_contains=(b"Unsupported option --bogus",))
    for flags in (("-tpdf",), ("--pdf",), ("--format", "pdf")):
        yield Case("unsupported-format-" + flags[0], (*flags, "flow.puml"), 1, inputs={"flow.puml": GOOD},
                   rust_only=True, stderr_contains=(b"No exporter available", b"pdf"))
    yield Case("activity-check-syntax", ("--check-syntax", "flow.puml"), 0,
               inputs={"flow.puml": ACTIVITY}, rust_only=True)
    yield Case("activity-svg-file", ("--svg", "flow.puml"), 0, inputs={"flow.puml": ACTIVITY},
               outputs={"flow.svg": ("Receive request", "ready?", "yes", "no", "Ship order", "Queue retry")},
               rust_only=True)
    yield Case("activity-png-pipe", ("--png", "--pipe"), 0, stdin=ACTIVITY,
               stdout=("png", 1), rust_only=True)
    for name, text, line in (("foreign-first", FOREIGN_BLOCK + GOOD, 1),
                             ("foreign-last", GOOD + FOREIGN_BLOCK, 4)):
        marker = b"unsupported diagram delimiter @startgantt"
        yield Case(name + "-file", ("--svg", "flow.puml"), 1,
                   inputs={"flow.puml": text}, outputs={"flow.svg": SEQUENCE},
                   rust_only=True, stderr_contains=(f"flow.puml:{line}".encode(), marker))
        yield Case(name + "-pipe", ("--svg", "--pipe"), 1, stdin=text,
                   stdout=("svg", SEQUENCE), rust_only=True,
                   stderr_contains=(f"<stdin>:{line}".encode(), marker))
        yield Case(name + "-syntax", ("-syntax",), 1, stdin=text,
                   stdout=SYNTAX, rust_only=True,
                   stderr_contains=(f"<stdin>:{line}".encode(), marker))
    yield Case("malformed-yaml-valid-uml-pipe", ("-tsvg", "-pipe"), 200, stdin=YAML_RECOVERY,
               stdout=("svg", ("Invalid YAML",), ("recovered sibling",)), rust_only=True,
               stderr_contains=(b"ERROR\n3\nInvalid YAML",))
    yield Case("yaml-indented-close-pipe", ("-tsvg", "-pipe"),
               stdin=YAML_MIXED.replace(b"@endyaml\n", b"  @endyaml\n"),
               stdout=("svg", ("first frame",), ("second", "beta", "alpha"), ("third",)), rust_only=True)
    yield Case("yaml-quoted-frame-marker-pipe", ("-tsvg", "-pipe"),
               stdin=b'@startyaml\nvalue: "before\n  @endyaml\n  @startuml\n  after"\n@endyaml\n' + GOOD,
               stdout=("svg", ("before @endyaml @startuml after",), SEQUENCE), rust_only=True)
    yield Case("yaml-legacy-without-redundant-close", ("-tsvg", "-pipe"),
               stdin=(YAML_FIXTURES / "legacy-terminator.puml").read_bytes().replace(b"@endyaml\n", b""),
               stdout=("svg", ("Juniper",), ("Rook", "Finch", "ping")), rust_only=True)
    yield Case("yaml-percent-before-quoted-legacy-frame", ("-tsvg", "-pipe"),
               stdin=b'@startyaml\nreading: %\nquoted: "before\n  @enduml\n  after"\n@enduml\n' + GOOD,
               stdout=("svg", ("%", "before @enduml after"), SEQUENCE), rust_only=True)
    yield Case("malformed-json-valid-files-pipe", ("-tsvg", "-pipe"), 200, stdin=DATA_RECOVERY,
               stdout=("svg", ("Expected a JSON value",), ("recovered", "next.txt")), rust_only=True,
               stderr=b"ERROR\n1\nExpected a JSON value\n")
    yield Case("malformed-json-valid-files-syntax", ("-syntax",), 200, stdin=DATA_RECOVERY,
               stdout=b"ERROR\n1\nExpected a JSON value\nFILES\n(Files)\n", rust_only=True)
    yield Case("standalone-creole-remains-foreign", ("--check-syntax", "text.puml"), 1,
               inputs={"text.puml": b"@startcreole\n= Title\nHello\n@endcreole\n"},
               rust_only=True, stderr_contains=(b"unsupported diagram delimiter @startcreole",))
    yield Case("unsafe-diagram-name", ("--svg", "src/input.puml"), 1, rust_only=True,
               inputs={"src/input.puml": GOOD.replace(b"@startuml", b"@startuml ../escape")},
               stderr_contains=(b"must stay inside the output directory",))

    yield Case("commented-foreign-marker", ("-syntax",), rust_only=True,
               stdin=b"/'\n@startgantt\n'/\n@startuml\n@enduml\n", stdout=b"OTHER\n(Empty)\n")
    only_pragma = b"@startuml\n!pragma layout smetana\n@enduml\n"
    yield Case("unclassified-nonempty-stdin", ("-syntax",), 200, stdin=only_pragma,
               rust_only=True, stderr_contains=(b"Could not identify the diagram family",))
    yield Case("unclassified-nonempty-file-check", ("--check-syntax", "flow.puml"), 200,
               inputs={"flow.puml": only_pragma}, rust_only=True,
               stderr_contains=(b"Could not identify the diagram family",))
    yield Case("semantic-component-error", ("-syntax",), 200,
               stdin=b"@startuml\ncomponent X\nport P\n@enduml\n",
               rust_only=True, stderr_contains=(b"<stdin>:3", b"Invalid owner for P"))
    yield Case("preserve-input-with-output-extension", ("--svg", "flow.svg"), 1,
               inputs={"flow.svg": GOOD}, rust_only=True,
               stderr_contains=(b"output would overwrite an input file",))
    yield Case("preserve-hardlinked-input", ("--svg", "flow.puml"), inputs={"flow.puml": GOOD},
               outputs={"flow.svg": SEQUENCE}, hardlinks={"flow.svg": "flow.puml"}, rust_only=True)
    yield Case("refuse-derived-output-symlink", ("--svg", "src/flow.puml"), 1,
               inputs={"src/flow.puml": GOOD, "outside.svg": b"original"},
               links={"src/flow.svg": "../outside.svg"}, rust_only=True,
               stderr_contains=(b"diagram filename crosses a symbolic link",))
    yield Case("refuse-local-include-symlink-escape", ("--svg", "--diagrs-allow", "local_files", "src/flow.puml"),
               200, inputs={"src/flow.puml": b"@startuml\n!include part.iuml\ncomponent X\n@enduml\n",
                            "outside.iuml": b"component Outside"},
               links={"src/part.iuml": "../outside.iuml"}, rust_only=True,
               stderr_contains=(b"local_files (destination refused by resolver)",))


def discovery(prefix, root, rust):
    for flag in ("-h", "-?", "-help", "--help", "-h:more", "-help:more", "--help-more", "-version", "--version"):
        result = invoke(prefix, root, (flag,), b"")
        assert result.returncode == 0 and not result.stderr, (flag, result)
        if "version" in flag:
            assert b"1.2026.2" in result.stdout, (flag, result.stdout)
            assert (b"diagrs" if rust else b"Java") in result.stdout
        else:
            for option in (b"--pipe", b"--svg", b"--check-syntax"):
                assert option in result.stdout, (flag, option)
            if rust:
                assert b"--diagrs-allow" in result.stdout


def png_label_control(prefix, root):
    a = invoke(prefix, root, ("-pipe",), GOOD)
    b = invoke(prefix, root, ("-pipe",), GOOD.replace(b": pay", b": changed label"))
    assert a.returncode == b.returncode == 0
    assert png_frames(a.stdout) != png_frames(b.stdout), "changing the source label must change rendered pixels"




def assert_live_stdin(prefix, root):
    for arguments in (("-pipe",), ("-syntax",)):
        with subprocess.Popen(
            ["/bin/sh", "-c", CALLER, "caller", *arguments],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
            cwd=root, env={"PATH": str(prefix)},
        ) as process:
            try:
                process.stdin.write(GOOD)
                process.stdin.flush()
                ready, _, _ = select.select([process.stdout], [], [], 20)
                assert ready, f"{arguments} produced no output with stdin open"
                first = os.read(process.stdout.fileno(), 4096)
                rest, stderr = process.communicate(timeout=20)
                assert first and process.returncode == 0 and not stderr, (arguments, stderr)
                if arguments == ("-syntax",):
                    assert first + rest == SYNTAX
                else:
                    assert len(png_frames(first + rest)) == 1
            finally:
                if process.poll() is None:
                    process.kill()

def assert_coinstalled(prefix, root):
    caller = (
        'test "$(command -v plantuml)" = "$PATH/plantuml" && '
        'test "$(command -v diagrs)" = "$PATH/diagrs" && '
        '! command -v java && diagrs --version && exec plantuml --version'
    )
    result = invoke(prefix, root, (), b"", caller)
    assert result.returncode == 0 and not result.stderr, result
    assert b"compatibility target 1.2026.2" in result.stdout, result
    assert_case(Case("co-installed-plantuml", ("--svg", "--pipe"), stdin=GOOD, stdout=("svg", SEQUENCE)),
                prefix, root / "co-installed")
    native = invoke(prefix, root, (), GOOD, 'exec diagrs render --format svg --notation plantuml -')
    assert native.returncode == 0 and not native.stderr, native
    svg_frames(native.stdout, (SEQUENCE,))
    selection = root / "native-selection"
    selection.mkdir()
    for name in ("blocks.puml", "selectors.puml"):
        shutil.copyfile(SELECTION / name, selection / name)
    for block in ("1", "2"):
        native = invoke(
            prefix, selection, ("--allow-local", ".", "--block", block, "selectors.puml"), b"",
            'exec diagrs render --format svg --notation plantuml "$@"',
        )
        assert native.returncode == 0 and not native.stderr, native
        svg_frames(native.stdout, (("Сервис",),), absent=("Не выбран",))

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jar", required=True, type=Path)
    parser.add_argument("--plantuml", required=True, type=Path)
    parser.add_argument("--native-cli", type=Path)
    args = parser.parse_args()
    jar = args.jar.resolve(strict=True)
    assert hashlib.sha256(jar.read_bytes()).hexdigest() == JAR_SHA256, "incorrect PlantUML JAR digest"
    java = shutil.which("java")
    assert java, "Java is required for the oracle leg"
    failures = []
    with TemporaryDirectory(prefix="diagrs-plantuml-cli-") as directory:
        root = Path(directory)
        oracle = root / "oracle-bin"
        candidate = root / "rust-bin"
        oracle.mkdir()
        candidate.mkdir()
        launcher = oracle / "plantuml"
        launcher.write_text("#!/bin/sh\nexec " + shlex.join((java, "-Djava.awt.headless=true", "-jar", str(jar))) + ' "$@"\n')
        launcher.chmod(0o755)
        shutil.copy2(args.plantuml, candidate / "plantuml")
        if args.native_cli:
            shutil.copy2(args.native_cli, candidate / "diagrs")
        for prefix, rust in ((oracle, False), (candidate, True)):
            discovery(prefix, root, rust)
            png_label_control(prefix, root)
            assert_live_stdin(prefix, root)

        for number, case in enumerate((*oracle_cases(), *rust_cases())):
            for prefix in (candidate,) if case.rust_only else (oracle, candidate):
                try:
                    assert_case(case, prefix, root / f"{number}-{prefix.name}")
                except (AssertionError, ElementTree.ParseError) as error:
                    failures.append(f"{case.name} [{prefix.name}]: {error}")
            print(f"{case.name}: {'FAIL' if any(f.startswith(case.name + ' [') for f in failures) else 'pass'}", flush=True)

        if args.native_cli:
            assert_coinstalled(candidate, root)
            print("co-installed native diagrs and plantuml on a JVM-free PATH: pass")
    if failures:
        for failure in failures:
            print(failure)
        return 1
    print(f"{len(oracle_cases())} paired cases and {len(list(rust_cases()))} shim-specific cases passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
