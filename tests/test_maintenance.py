"""Repository maintenance and source-documentation contracts."""
from pathlib import Path
import re
import tomllib
import unittest


ROOT = Path(__file__).resolve().parents[1]


class MaintenanceTests(unittest.TestCase):
    def test_shared_public_documentation_profile(self):
        profile = tomllib.loads((ROOT / ".github/repository-profile.toml").read_text())
        self.assertEqual(profile, {"profile": "legra-ai/public"})

    def test_daily_dependabot_matches_actual_ecosystems_and_scoped_messages(self):
        config = (ROOT / ".github/dependabot.yml").read_text()
        updates = re.findall(
            r"(?ms)^  - package-ecosystem: ([\w-]+)\n(.*?)(?=^  - package-ecosystem:|\Z)",
            config,
        )
        expected = {"github-actions"}
        if (ROOT / "Cargo.toml").is_file():
            expected.add("cargo")
        self.assertEqual({name for name, _ in updates}, expected)
        self.assertEqual(len(updates), len(expected))
        for name, block in updates:
            with self.subTest(ecosystem=name):
                self.assertIn("interval: daily", block)
                self.assertIn("directory: /", block)
                prefix = "ci" if name == "github-actions" else "build"
                self.assertRegex(block, rf"commit-message:\n      prefix: {prefix}\n      include: scope")
                self.assertIn("applies-to: security-updates", block)

    def test_title_validation_uses_trusted_metadata_without_checkout(self):
        workflow = (ROOT / ".github/workflows/conventional-commits.yml").read_text()
        self.assertIn("pull_request_target:", workflow)
        self.assertIn("edited", workflow)
        self.assertIn("pull-requests: read", workflow)
        self.assertRegex(
            workflow,
            r"legra-ai/github-actions/\.github/actions/conventional-commit@[0-9a-f]{40}",
        )
        self.assertNotIn("actions/checkout", workflow)
        self.assertNotIn("contents: write", workflow)

    def test_dependabot_merge_requires_successful_pr_ci_and_shared_guard(self):
        workflow = (ROOT / ".github/workflows/dependabot-merge.yml").read_text()
        self.assertIn("workflow_run:", workflow)
        self.assertIn("workflows: [CI]", workflow)
        self.assertIn("github.event.workflow_run.conclusion == 'success'", workflow)
        self.assertIn("github.event.workflow_run.event == 'pull_request'", workflow)
        self.assertRegex(
            workflow,
            r"legra-ai/github-actions/\.github/actions/merge-tested-dependabot@[0-9a-f]{40}",
        )
        self.assertIn("secrets.RELEASE_MERGER_APP_ID", workflow)
        self.assertNotIn("actions/checkout", workflow)
        self.assertNotIn("gh pr merge", workflow)

    def test_ci_checks_both_documentation_and_maintenance(self):
        workflow = (ROOT / ".github/workflows/ci.yml").read_text()
        self.assertIn("name: CI", workflow)
        self.assertIn("python3 scripts/test_grapharch_pages.py", workflow)
        self.assertIn("python3 -m unittest discover -s tests", workflow)
        if (ROOT / "Cargo.toml").is_file():
            self.assertIn("cargo", workflow)
        else:
            self.assertNotIn("cargo test", workflow)

    def test_merge_waits_for_independently_required_checks_before_shared_guard(self):
        workflow = (ROOT / ".github/workflows/dependabot-merge.yml").read_text()
        self.assertIn("gh pr checks", workflow)
        self.assertIn("--required --watch --fail-fast", workflow)
        self.assertIn('-- "$HEAD_BRANCH"', workflow)
        self.assertIn("GH_TOKEN: ${{ github.token }}", workflow)
        for permission in ["checks: read", "statuses: read", "pull-requests: read"]:
            self.assertIn(permission, workflow)
        self.assertLess(workflow.index("gh pr checks"), workflow.index("actions/create-github-app-token@"))
        self.assertLess(
            workflow.index("gh pr checks"),
            workflow.index(".github/actions/merge-tested-dependabot@"),
        )

    def test_source_markdown_links_and_local_anchors_resolve(self):
        for source in [ROOT / "README.md", *sorted((ROOT / "docs").rglob("*.md"))]:
            for target in re.findall(r"\[[^\]]+\]\(([^)]+)\)", source.read_text()):
                if "://" in target:
                    continue
                name, _, fragment = target.partition("#")
                destination = (source.parent / name).resolve() if name else source
                with self.subTest(source=source.relative_to(ROOT), link=target):
                    self.assertTrue(destination.is_file())
                    if fragment:
                        anchors = {
                            re.sub(r"[^\w -]", "", line.lstrip("# ").lower()).replace(" ", "-")
                            for line in destination.read_text().splitlines()
                            if line.startswith("#")
                        }
                        self.assertIn(fragment, anchors)


if __name__ == "__main__":
    unittest.main()
