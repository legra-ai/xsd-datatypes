"""Run shipped Rust tests from the actual crate with its pinned compiler."""
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import tomllib


def main():
    root = Path(__file__).resolve().parents[1]
    package = tomllib.loads((root / "Cargo.toml").read_text())["package"]
    stem = f"{package['name']}-{package['version']}"
    toolchain = subprocess.check_output(
        ["rustup", "show", "active-toolchain"], cwd=root, text=True
    ).split()[0]
    environment = dict(os.environ, RUSTUP_TOOLCHAIN=toolchain)
    tests = subprocess.check_output(
        ["git", "ls-files", "tests/", "src/", "docs/"], cwd=root, text=True
    ).splitlines()
    tests = [name for name in tests if name.endswith(".rs") or (name.startswith("docs/") and name.endswith(".md"))]
    if not any(name.startswith("tests/") for name in tests):
        raise RuntimeError("No tracked integration tests found")
    with tempfile.TemporaryDirectory(prefix="xsd-datatypes-package-") as directory:
        target = Path(directory)
        subprocess.run(
            ["cargo", "package", "--allow-dirty", "--no-verify", "--locked", "--target-dir", str(target)],
            cwd=root, env=environment, check=True,
        )
        with tarfile.open(target / "package" / f"{stem}.crate") as archive:
            for name in [*tests, "LICENSE-APACHE", "LICENSE-MIT", "NOTICE"]:
                payload = archive.extractfile(f"{stem}/{name}")
                if payload is None or payload.read() != (root / name).read_bytes():
                    raise RuntimeError(f"Missing or changed package source: {name}")
            archive.extractall(target / "unpacked", filter="data")
        for selection in ["--all-targets", "--doc"]:
            subprocess.run(
                ["cargo", "test", "--locked", selection,
                 "--target-dir", str(root / "target/package-tests")],
                cwd=target / "unpacked" / stem, env=environment, check=True,
            )

if __name__ == "__main__":
    main()
