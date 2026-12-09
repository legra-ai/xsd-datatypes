"""The first real crate must publish only the exact fully tested source."""
from pathlib import Path
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[1]

class CrateReleaseTests(unittest.TestCase):
    def test_validation_and_publication_share_prepared_source(self):
        workflow = (ROOT / ".github/workflows/ci.yml").read_text()
        for name in ["plan:", "prepare:", "windows:", "publish:"]:
            self.assertIn(name, workflow)
        self.assertIn("needs: [prepare, test, windows]", workflow)
        self.assertGreaterEqual(workflow.count("ref: ${{ needs.prepare.outputs.revision }}"), 3)
        self.assertIn("crate: xsd-datatypes", workflow)
        self.assertIn("python3 scripts/test-package.py", workflow)
        self.assertIn("--prerelease", workflow)
        self.assertIn("secrets.CRATES_IO_TOKEN", workflow)
        self.assertNotIn("cargo publish", workflow)

    def test_portable_core_has_no_semantic_consumer_dependencies(self):
        package = tomllib.loads((ROOT / "Cargo.toml").read_text())
        self.assertEqual(package["package"]["license"], "MIT OR Apache-2.0")
        forbidden = {"rdf-reasoning", "rdf-structural-model", "datalog-structural-model", "inference-engine"}
        self.assertTrue(forbidden.isdisjoint(package["dependencies"]))
        for name in ["src/**/*.rs", "tests/**/*.rs", "NOTICE", "LICENSE-MIT", "LICENSE-APACHE"]:
            self.assertIn(name, package["package"]["include"])

if __name__ == "__main__":
    unittest.main()
