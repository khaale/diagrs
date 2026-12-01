# /// script
# requires-python = ">=3.10"
# dependencies = ["jsonschema==4.25.1"]
# ///

"""Test Java-free verification of gallery reference evidence."""

from copy import deepcopy
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest

sys.dont_write_bytecode = True
import publish
import upstream


class ReferenceEvidenceTest(unittest.TestCase):
    def setUp(self):
        self.case = publish.load_case(publish.HERE / "cases/local-include.json")
        self.directory = TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        for entry in [self.case["input"], *self.case["resources"]]:
            path = self.root / entry["file"]
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(publish.fixture_path(entry["file"]).read_bytes())
        oracle = self.root / self.case["upstream"]
        oracle.write_bytes(publish.fixture_path(self.case["upstream"]).read_bytes())
        self.facts = self.read_facts()
        self.svg = self.root / upstream.asset_name(self.case, 1)
        self.svg.write_bytes(b'<svg xmlns="http://www.w3.org/2000/svg" '
                             b'data-diagram-type="DESCRIPTION"><g/></svg>')
        self.elk = self.root / upstream.elk_asset_name(self.case, 1)
        self.elk.write_bytes(self.svg.read_bytes())
        self.record = {
            **self.facts,
            "results": [
                {"status": "accepted", "type": "DESCRIPTION",
                 "elk": {"status": "accepted", "svg_sha256": upstream.digest(self.elk.read_bytes())},
                 "svg_sha256": upstream.digest(self.svg.read_bytes())}
            ],
        }

    def read_facts(self):
        facts, _ = upstream.prepare_case(self.case, publish.BASELINE, self.root.joinpath)
        return facts

    def check_evidence(self, record):
        return upstream.recorded_assets(self.root, self.case, self.read_facts(), record)

    def test_reads_matching_evidence(self):
        results, assets = self.check_evidence(self.record)
        self.assertEqual(results, self.record["results"])
        self.assertEqual(assets, {p.name: p.read_bytes() for p in (self.svg, self.elk)})

    def test_rejects_missing_elk_evidence(self):
        self.elk.unlink()
        with self.assertRaisesRegex(ValueError, "missing or stale upstream ELK"):
            self.check_evidence(self.record)

    def test_rejects_source_or_resource_drift(self):
        for entry in [self.case["input"], *self.case["resources"]]:
            with self.subTest(identity=entry["name"]):
                path = self.root / entry["file"]
                original = path.read_bytes()
                path.write_bytes(original + b"\n")
                with self.assertRaisesRegex(ValueError, "stale upstream fixture provenance"):
                    self.check_evidence(self.record)
                path.write_bytes(original)

    def test_rejects_retired_syntax_provenance(self):
        del self.case["upstream"]
        with self.assertRaisesRegex(ValueError, "stale upstream fixture provenance"):
            self.check_evidence(self.record)

    def test_requires_toolchain_provenance(self):
        manifest_path = self.root / upstream.MANIFEST
        manifest = {"schema_version": 1, "renderer": upstream.renderer_identity(publish.BASELINE)}
        toolchain = {"platform": "platform", "java": "java", "graphviz": "graphviz"}
        for missing in (None, *toolchain):
            with self.subTest(missing=missing):
                if missing:
                    manifest["toolchain"] = {**toolchain, missing: ""}
                manifest_path.write_text(json.dumps(manifest), encoding="utf-8")
                with self.assertRaisesRegex(ValueError, "missing upstream toolchain provenance"):
                    publish.load_manifest(manifest_path)

    def test_rejects_missing_or_surplus_block_results(self):
        for count in (0, 2):
            with self.subTest(count=count):
                record = deepcopy(self.record)
                record["results"] *= count
                with self.assertRaisesRegex(ValueError, "missing or surplus upstream block"):
                    self.check_evidence(record)

    def test_rejects_modified_and_missing_svg(self):
        self.svg.write_bytes(self.svg.read_bytes() + b"\n")
        with self.assertRaisesRegex(ValueError, "missing or stale upstream SVG"):
            self.check_evidence(self.record)
        self.svg.unlink()
        with self.assertRaisesRegex(ValueError, "missing or stale upstream SVG"):
            self.check_evidence(self.record)

    def test_url_evidence_pins_offline_transport(self):
        case = publish.load_case(publish.HERE / "cases/m6-url-include.json")
        facts, _ = upstream.prepare_case(case, publish.BASELINE, publish.fixture_path)
        self.assertEqual(facts["url_transport"], {
            "mode": "offline-exact-snapshots",
            "launcher_sha256": upstream.digest(upstream.URL_ORACLE.read_bytes()),
        })
        record = {**facts, "results": [
            {"status": "rejected", "line": 0, "message": "cannot include nested/child.iuml"}
        ]}
        results, assets = upstream.recorded_assets(self.root, case, facts, record)
        self.assertEqual(results, record["results"])
        self.assertEqual(assets, {})
        record["url_transport"] = None
        with self.assertRaisesRegex(ValueError, "stale upstream fixture provenance"):
            upstream.recorded_assets(self.root, case, facts, record)


if __name__ == "__main__":
    unittest.main()
