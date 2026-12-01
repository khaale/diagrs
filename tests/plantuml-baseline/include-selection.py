# /// script
# requires-python = ">=3.10"
# dependencies = ["jsonschema==4.25.1"]
# ///

"""Replay the pinned Java local selection and repetition observations."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from shutil import copytree
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.dont_write_bytecode = True
from check import java_command

FIXTURES = Path(__file__).resolve().parents[1] / "pipeline-consumer/fixtures/include-selection"
FIRST = 'component "Не выбран" as Other'
NETWORK = ('component "Клиент" as Client', 'component "Хранилище" as Store', "Client --> Store : чтение")
PROBES = [
    ("default-first", "!include blocks.puml", 0, (FIRST,)),
    ("named", "!include blocks.puml!detail", 0, (FIRST,)),
    ("indexed", "!include blocks.puml!1", 0, (FIRST,)),
    ("missing-block", "!include blocks.puml!missing", 0, (FIRST,)),
    ("missing-index", "!include blocks.puml!9", 0, (FIRST,)),
    ("repeat", "!include blocks.puml!detail\n!include blocks.puml!0", 0, (FIRST, FIRST)),
    ("repeat-once", "!include blocks.puml!0\n!include_once ./blocks.puml!0", 0, (FIRST, FIRST)),
    ("repeat-many", "!include_once blocks.puml!0\n!include_many blocks.puml!0", 0, (FIRST, FIRST)),
    ("nested-subpart", "!includesub defs/parts.iuml!network", 0, NETWORK),
    ("repeat-subpart", "!includesub defs/parts.iuml!network\n!includesub defs/parts.iuml!network", 0, NETWORK * 2),
    ("missing-subpart", "!includesub defs/parts.iuml!absent", 200, ()),
    ("invalid-subpart", "!includesub malformed.iuml!example", 200, ()),
    ("missing-file", "!include missing.iuml!1", 200, ()),
    ("local-subpart", "!startsub unit\ncomponent Unit\n!endsub\n!includesub unit", 0,
     ("component Unit", "component Unit")),
    ("redefined-subpart", "!startsub unit\ncomponent First\n!endsub\n"
     "!startsub unit\ncomponent Last\n!endsub\n!includesub unit", 0,
     ("component First", "component Last", "component Last")),
    ("forward-subpart", "!includesub unit\n!startsub unit\ncomponent Unit\n!endsub", 200, ()),
]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jar", type=Path, required=True)
    java = java_command(parser.parse_args().jar.resolve())
    with TemporaryDirectory(prefix="diagrs-include-probes-") as directory:
        root = Path(directory) / "fixtures"
        copytree(FIXTURES, root)
        (root / "malformed.iuml").write_text(
            "!startsub not-valid\ncomponent Ignore\n!endsub\n"
            "!startsub example\ncomponent Leaf\n!endsub\n",
            encoding="utf-8",
        )

        def probe(case):
            name, body, status, expected = case
            source = root / f"{name}.puml"
            source.write_text(f"@startuml\ncomponent Entry\n{body}\n@enduml\n", encoding="utf-8")
            result = subprocess.run(
                [*java, "-charset", "UTF-8", "-preproc", source.name],
                cwd=root, capture_output=True, timeout=30,
            )
            output = source.with_suffix(".preproc").read_text(encoding="utf-8")
            actual = tuple(line for line in output.splitlines() if line.startswith(("component ", "Client --> ")))
            if (result.returncode, actual) != (status, ("component Entry", *expected)):
                raise ValueError(f"{name}: unexpected exit {result.returncode} and commands {actual!r}")
            return f"{name}: exit {status}, {len(expected)} included commands"

        with ThreadPoolExecutor(max_workers=4) as pool:
            for outcome in pool.map(probe, PROBES):
                print(outcome)


if __name__ == "__main__":
    main()
