"""Extract the supported Marshal decisions directly from the locked release."""

import os
from pathlib import Path, PurePosixPath
import subprocess
import sys
from tempfile import TemporaryDirectory

from project import PACKAGE, ROOT, locked_archive


def extract_llbc(charon, source, llbc):
    with locked_archive() as archive:
        members = archive.getmembers()
        for member in members:
            path = PurePosixPath(member.name)
            if (
                path.parts[:1] != (PACKAGE,)
                or ".." in path.parts
                or not (member.isdir() or member.isfile())
            ):
                raise ValueError(f"Unexpected archive member: {member.name}")
        archive.extractall(source, members=members)
    cache = ROOT / "verification/coded-parent/target/marshal-release"
    subprocess.run(
        [
            charon,
            "cargo",
            "--preset=aeneas",
            "--start-from",
            "crate::marshal::application::validation::is_valid_reproposal_at_verify",
            "--start-from",
            "crate::marshal::application::validation::is_inferred_reproposal_at_certify",
            "--start-from",
            "{impl core::cmp::PartialEq for crate::types::coding::Commitment}::eq",
            "--dest-file",
            llbc,
            "--",
            "--locked",
            "--lib",
        ],
        cwd=Path(source) / PACKAGE,
        env={**os.environ, "CARGO_TARGET_DIR": str(cache)},
        check=True,
    )


def main():
    charon, aeneas, stage, library = sys.argv[1:]
    if os.path.dirname(charon):
        charon = str(Path(charon).resolve())
    stage = Path(stage).resolve()
    llbc = stage / "marshal-release.llbc"
    # Keep the archived Cargo package outside the enclosing Tempo workspace.
    with TemporaryDirectory(prefix="tempo-marshal-release-") as source:
        extract_llbc(charon, source, llbc)
    subprocess.run(
        [
            aeneas,
            "-backend", "lean",
            "-split-files",
            "-loops-to-rec",
            "-extra-includes", "CommonwareVerification.Prelude",
            "-dest", stage,
            "-subdir", f"{library}/Gen/Release",
            llbc,
        ],
        check=True,
    )


if __name__ == "__main__":
    main()
