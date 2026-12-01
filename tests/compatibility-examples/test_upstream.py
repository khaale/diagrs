# /// script
# requires-python = ">=3.10"
# dependencies = ["jsonschema==4.25.1"]
# ///

"""Test Java-free verification and presentation of gallery reference evidence."""

from copy import deepcopy
import json
from pathlib import Path
import re
import sys
from tempfile import TemporaryDirectory
import unittest

sys.dont_write_bytecode = True
import publish
import upstream
import acceptance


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


class ComparisonOrderTest(unittest.TestCase):
    def render(self, case_id):
        case = publish.load_case(publish.HERE / "cases" / f"{case_id}.json")
        manifest = publish.load_manifest(publish.OUTPUT / upstream.MANIFEST)
        facts, _ = upstream.prepare_case(case, publish.BASELINE, publish.fixture_path)
        references, assets = upstream.recorded_assets(
            publish.OUTPUT, case, facts, manifest["cases"][case_id]
        )
        observed = {
            "blocks": {"1": {"completeness": "Complete", "family": "diagrs.structural", "diagnostics": []}},
            "previews": [{
                "engine": "elk",
                "svg": (publish.OUTPUT / publish.image_name(case, 1)).read_text(encoding="utf-8"),
            }],
        }
        markdown = publish.markdown(case, observed, [], references, "test", False)
        html = publish.gallery_case(case, observed, references, assets, "test")
        return [
            (markdown, re.findall(r"!\[[^\]]+\]\(([^)]+)\)", markdown)),
            (html, re.findall(r'<img [^>]+src="([^"]+)"', html)),
        ]

    def test_java_elk_and_diagrs_precede_conventional(self):
        case = {"id": "project-puml-architecture"}
        for _, images in self.render(case["id"]):
            self.assertEqual(images, [
                upstream.elk_asset_name(case, 1),
                publish.image_name(case, 1),
                upstream.asset_name(case, 1),
            ])

    def test_authored_elk_is_displayed_once(self):
        case = {"id": "component-layout"}
        for page, images in self.render(case["id"]):
            self.assertEqual(images, [upstream.asset_name(case, 1), publish.image_name(case, 1)])
            self.assertIn("Identical to the authored reference.", page)
            self.assertNotIn("Conventional", page)

    def test_elk_failure_keeps_the_conventional_image_separate(self):
        for case_id in ("component-ports", "component-styles"):
            with self.subTest(case=case_id):
                case = {"id": case_id}
                for page, images in self.render(case_id):
                    self.assertEqual(images, [publish.image_name(case, 1), upstream.asset_name(case, 1)])
                    self.assertIn("ELK rendering failed.", page)
                    self.assertIn("NullPointerException", page)
                    self.assertIn("Conventional", page)
                    self.assertLess(page.index("ELK rendering failed."), page.index(images[0]))


class AcceptanceEvidenceTest(unittest.TestCase):
    def test_extracts_the_pinned_client_block_without_changing_bytes(self):
        body = b"@startuml Component Diagram\r\ncomponent X\r\n@enduml\r\n"
        source = b"preamble outside the block\r\n" + body + b"\r\n"
        pin = {
            "origin": "test", "path": "diagram.puml", "sha256": upstream.digest(source),
            "block": {"name": "Component Diagram", "sha256": upstream.digest(body)},
        }
        case = {"id": "test", "source": pin}
        catalog = {"sources": {"test": {"repository": "test/repo", "revision": "revision"}}}
        with TemporaryDirectory() as directory:
            cache = Path(directory)
            path = cache / f"{pin['sha256']}.puml"
            path.write_bytes(source)
            actual, _ = acceptance.external_source(case, catalog, cache, fetch=False)
            self.assertEqual(actual, body)
            path.write_bytes(source + b" ")
            with self.assertRaisesRegex(ValueError, "expected SHA-256"):
                acceptance.external_source(case, catalog, cache, fetch=False)

    def test_routing_counts_only_proper_crossings(self):
        svg = publish.ElementTree.fromstring(
            '<svg xmlns="http://www.w3.org/2000/svg">'
            '<path stroke="#465b73" d="M0 10 L20 10 M18 8 L20 10"/>'
            '<path stroke="#465b73" d="M10 0 L10 20 M8 18 L10 20"/>'
            '<path stroke="#465b73" d="M20 0 L20 10 M18 8 L20 10"/>'
            '</svg>'
        )
        self.assertEqual(acceptance.routing_counts(svg, "diagrs"), {
            "shafts": 3, "proper_crossings": 1, "bends": 0,
            "shared_shaft_length_px": 0.0, "near_parallel_length_px": 0.0,
        })

    def test_routing_counts_shared_and_close_perpendicular_offsets(self):
        svg = publish.ElementTree.fromstring(
            '<svg xmlns="http://www.w3.org/2000/svg">'
            '<path stroke="#465b73" d="M0 10 L20 10 M18 8 L20 10"/>'
            '<path stroke="#465b73" d="M5 10 L20 10 M18 8 L20 10"/>'
            '<path stroke="#465b73" d="M10 14 L20 14 M18 12 L20 14"/>'
            '<path stroke="#465b73" d="M5 20 L20 20 M18 18 L20 20"/>'
            '</svg>'
        )
        self.assertEqual(acceptance.routing_counts(svg, "diagrs"), {
            "shafts": 4, "proper_crossings": 0, "bends": 0,
            "shared_shaft_length_px": 15.0, "near_parallel_length_px": 35.0,
        })

    def test_java_glyphs_keep_qualified_names_and_use_source_clusters(self):
        java = {
            "layout": "ELK", "conventional_image": "source.svg",
            "glyphs": {"H.X": {"entity": ["rect"]},
                       "P.Dup": {"entity": ["rect"]}, "Q.Dup": {"entity": ["path"]}},
        }
        with TemporaryDirectory() as directory:
            path = Path(directory)
            (path / "source.svg").write_text(
                '<svg><g class="cluster" data-qualified-name="metadata"><path/></g></svg>',
                encoding="utf-8",
            )
            result = acceptance.focused_glyphs(java, path, ["X", "Dup", "metadata"])
        self.assertEqual(result["X"], {
            "qualified_name": "H.X", "layout": "ELK", "primitives": {"entity": ["rect"]},
        })
        self.assertEqual(result["Dup"], {"ambiguous_qualified_names": ["P.Dup", "Q.Dup"], "layout": "ELK"})
        self.assertEqual(result["metadata"], {
            "qualified_name": "metadata", "layout": "source-default", "primitives": {"cluster": ["path"]},
        })

    def test_missing_diagrs_image_keeps_java_image_and_analysis_link(self):
        java = {"layout": "ELK", "type": "DESCRIPTION", "image": "java.svg", "native_size": [20, 10]}
        preview = {"unavailable": "render-error", "message": "Layout failed"}
        run = {"id": "default", "family": "diagrs.structural", "completeness": "Partial", "preview": preview}
        case = {"id": "test", "title": "Missing preview", "origin": None, "java": java, "diagrs": [run]}
        compact = {"model": {"focus": {}}, "preview": preview}
        page = acceptance.gallery([case], {"test": {"java": java, "diagrs": [compact]}},
                                  {"external": []}, "revision", {"version": "1", "build": "old"})
        self.assertIn('src="test/java.svg"', page)
        self.assertIn("<p>Layout failed</p>", page)
        self.assertIn('href="test/default-observation.json"', page)

    def test_gallery_pairs_share_scale_and_identify_analysis_status(self):
        java = {"layout": "ELK", "type": "DESCRIPTION", "image": "java.svg", "native_size": [20, 10]}
        preview = {"engine": "elk", "image": "diagrs.svg", "native_size": [40, 40]}
        run = {"id": "bundled", "grants": ["bundled_libraries"], "family": "diagrs.structural",
               "completeness": "Complete", "preview": preview}
        case = {"id": "test", "title": "Scale", "origin": None, "java": java, "diagrs": [run]}
        compact = {"model": {"focus": {}}, "preview": preview}
        page = acceptance.gallery([case], {"test": {"java": java, "diagrs": [compact]}},
                                  {"external": []}, "revision", {"version": "1", "build": "old"})
        self.assertIn("Java PlantUML 1 (old) · ELK", page)
        self.assertIn('href="test/java.svg"><img src="test/java.svg"', page)
        self.assertIn('href="test/diagrs.svg"><img src="test/diagrs.svg"', page)
        self.assertIn("--native-width:20px;--fit-width:50.00000000%;--fit-height:35.00000000vh", page)
        self.assertIn("--native-width:40px;--fit-width:100.00000000%;--fit-height:70.00000000vh", page)
        self.assertIn("Analysis: complete · diagrs.structural", page)
        self.assertIn("Preview: rendered", page)
        self.assertIn("Enabled input grants: <code>bundled_libraries</code>", page)

    def test_gallery_rebuild_rejects_broken_links_before_replacing_html(self):
        with TemporaryDirectory() as directory:
            path = Path(directory)
            (path / "index.html").write_text("previous page", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "missing gallery asset"):
                acceptance.write_gallery(path, {"cases": [], "diagrs_revision": "revision", "renderer": {}},
                                         {"cases": {}}, {"external": []})
            self.assertEqual((path / "index.html").read_text(encoding="utf-8"), "previous page")


if __name__ == "__main__":
    unittest.main()
