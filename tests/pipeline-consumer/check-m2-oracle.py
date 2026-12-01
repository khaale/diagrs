"""Check M2 fixture acceptance independently of the diagrs component frontend."""

import hashlib
from pathlib import Path
import subprocess
import sys


def main():
    jar = Path(sys.argv[1]).resolve()
    expected_digest = "7a3eacbccd08311f14b107b1254e179adc1f81fa8bd52bbaf563a37f00ea026f"
    if hashlib.sha256(jar.read_bytes()).hexdigest() != expected_digest:
        raise SystemExit("Expected the pinned PlantUML 1.2026.2 oracle JAR")

    fixtures = Path(__file__).parent / "fixtures" / "m2"
    cases = {
        "expansion": (0, ["DESCRIPTION"]),
        "ports": (0, ["DESCRIPTION"]),
        "unsupported": (0, ["DESCRIPTION"]),
        "identity": (0, ["DESCRIPTION", "(4 entities)"]),
        "comments": (0, ["DESCRIPTION", "(3 entities)"]),
        "expressions": (0, ["DESCRIPTION"]),
        "invalid": (200, ["ERROR", "2"]),
        "unknown": (200, ["ERROR", "2"]),
    }
    passed = True
    for case, (status, prefix) in cases.items():
        result = subprocess.run(
            ["java", "-Djava.awt.headless=true", "-jar", str(jar), "-charset", "UTF-8", "-syntax"],
            cwd=fixtures,
            input=(fixtures / f"{case}.puml").read_bytes(),
            capture_output=True,
            timeout=30,
        )
        lines = result.stdout.decode("utf-8").splitlines()
        matches = result.returncode == status and lines[: len(prefix)] == prefix
        verdict = "matches" if matches else f"expected exit {status} and {prefix!r}"
        print(f"{case}: exit {result.returncode}, {lines!r} ({verdict})")
        passed &= matches
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
